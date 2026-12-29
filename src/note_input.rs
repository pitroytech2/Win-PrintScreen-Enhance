//! Typing window that runs at normal rights while the app itself runs as administrator.
//!
//! Windows does not let a normal-rights program (UniKey, EVKey, ...) see or send keys to an
//! elevated window, so Vietnamese typing fails there. The elevated overlay therefore starts
//! this small off-screen EDIT at the shell's rights, gives it the keyboard, and reads the text
//! back. Everything is pulled by the overlay: the elevated side accepts no messages from here.
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::ffi::c_void;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, SetFocus, VK_CONTROL, VK_ESCAPE, VK_RETURN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Command line switch that turns the EXE into the typing window.
pub const ARG: &str = "--note-input";

const CLASS: PCWSTR = w!("SmartSnipNoteInput");
const MSG_EDIT: u32 = WM_APP + 41;
const MSG_OPEN: u32 = WM_APP + 42;
const MSG_CLOSE: u32 = WM_APP + 43;
const MSG_TAKE: u32 = WM_APP + 44;
const EM_GETSEL: u32 = 0x00B0;
const EM_SETSEL: u32 = 0x00B1;
const EM_CANUNDO: u32 = 0x00C6;
const EM_EMPTYUNDOBUFFER: u32 = 0x00CD;
const REPLY_MS: u32 = 250;
const MAX_MISSES: u8 = 3;
const OFFSCREEN: i32 = -3200;
const MAX_UNITS: usize = 64 * 1024;

/// Keys the overlay handles itself, in the order they were pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Commit,
    Undo,
    Redo,
    Wheel(i16),
}

impl Command {
    fn pack(self) -> isize {
        match self {
            Command::Commit => 1,
            Command::Undo => 2,
            Command::Redo => 3,
            Command::Wheel(d) => 4 | ((d as u16 as isize) << 16),
        }
    }

    fn unpack(v: isize) -> Option<Self> {
        match v & 0xFF {
            1 => Some(Command::Commit),
            2 => Some(Command::Undo),
            3 => Some(Command::Redo),
            4 => Some(Command::Wheel((v >> 16) as u16 as i16)),
            _ => None,
        }
    }
}

/// Raw UTF-16 text and selection of an EDIT control.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EditState {
    pub text: Vec<u16>,
    pub sel: (u32, u32),
}

/// `None` when the window is gone or does not answer in time.
unsafe fn ask(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> Option<isize> {
    let mut out = 0usize;
    let flags = SMTO_ABORTIFHUNG | SMTO_BLOCK;
    let ok = SendMessageTimeoutW(hwnd, msg, WPARAM(wp), LPARAM(lp), flags, REPLY_MS, Some(&mut out));
    (ok.0 != 0).then_some(out as isize)
}

/// Works for our own EDIT and for one in another process, where `GetWindowTextW` does not.
pub unsafe fn read_edit(edit: HWND) -> Option<EditState> {
    let (mut start, mut end) = (0u32, 0u32);
    ask(edit, EM_GETSEL, &mut start as *mut u32 as usize, &mut end as *mut u32 as isize)?;
    let len = (ask(edit, WM_GETTEXTLENGTH, 0, 0)?.max(0) as usize).min(MAX_UNITS);
    let mut text = vec![0u16; len + 1];
    let copied = ask(edit, WM_GETTEXT, text.len(), text.as_mut_ptr() as isize)?;
    text.truncate((copied.max(0) as usize).min(len));
    let cap = text.len() as u32;
    let sel = (start.min(cap), end.min(cap));
    Some(EditState { text, sel })
}

/// Undo the last typing step. False when the EDIT has nothing to undo.
pub unsafe fn undo_edit(edit: HWND) -> bool {
    if ask(edit, EM_CANUNDO, 0, 0).unwrap_or(0) == 0 {
        return false;
    }
    let _ = ask(edit, WM_UNDO, 0, 0);
    // Classic EDIT would redo on the next undo; clear its slot instead.
    let _ = ask(edit, EM_EMPTYUNDOBUFFER, 0, 0);
    true
}

pub unsafe fn select_all(edit: HWND) {
    let _ = ask(edit, EM_SETSEL, 0, -1);
}

pub unsafe fn write_edit(edit: HWND, state: &EditState) -> Option<()> {
    let wide: Vec<u16> = state.text.iter().copied().chain([0]).collect();
    ask(edit, WM_SETTEXT, 0, wide.as_ptr() as isize)?;
    ask(edit, EM_SETSEL, state.sel.0 as usize, state.sel.1 as isize)?;
    Some(())
}

/// The overlay's end of the link.
pub struct NoteInput {
    title: Vec<u16>,
    host: HWND,
    edit: HWND,
    open: bool,
    last: EditState,
    misses: u8,
    had_keyboard: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    Open,
    Starting,
    Dead,
}

/// The EDIT must live inside the typing window's own process. Otherwise a program posing as
/// that window could point the elevated overlay at an edit box it may not touch itself.
unsafe fn is_own_child(host: HWND, edit: HWND) -> bool {
    let pid = |hwnd: HWND| {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        pid
    };
    IsChild(host, edit).as_bool() && pid(host) != 0 && pid(host) == pid(edit)
}

impl NoteInput {
    /// Start the typing window in the background, so choosing a tool never waits for it.
    pub fn start(owner: HWND) -> Self {
        let token = Self::token(owner);
        let args = [ARG.to_string(), token.clone(), (owner.0 as isize).to_string()];
        std::thread::spawn(move || {
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            let _ = crate::win_integration::spawn_unelevated_self_args(&args);
        });
        Self::attach(&token)
    }

    fn token(owner: HWND) -> String {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        format!("ss-{}-{:x}-{nanos:x}", std::process::id(), owner.0 as isize)
    }

    fn attach(token: &str) -> Self {
        Self {
            title: token.encode_utf16().chain([0]).collect(),
            host: HWND::default(),
            edit: HWND::default(),
            open: false,
            last: EditState::default(),
            misses: 0,
            had_keyboard: false,
        }
    }

    /// Count an unanswered request. True once the window is gone or silent three times running,
    /// so one slow moment on a busy machine does not end Vietnamese typing.
    unsafe fn missed(&mut self) -> bool {
        self.misses = self.misses.saturating_add(1);
        self.misses >= MAX_MISSES || !IsWindow(self.host).as_bool()
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn edit(&self) -> HWND {
        self.edit
    }

    /// Hand the text over once the window exists.
    pub unsafe fn try_open(&mut self, state: EditState, width: i32) -> Opening {
        if self.host.0.is_null() {
            match FindWindowW(CLASS, PCWSTR(self.title.as_ptr())) {
                Ok(host) => self.host = host,
                Err(_) => return Opening::Starting,
            }
        }
        if self.edit.0.is_null() {
            if let Some(edit) = ask(self.host, MSG_EDIT, 0, 0) {
                let edit = HWND(edit as *mut c_void);
                if !is_own_child(self.host, edit) {
                    return Opening::Dead;
                }
                self.edit = edit;
            }
        }
        let opened = !self.edit.0.is_null()
            && ask(self.host, MSG_OPEN, width.max(1) as usize, 0)
                .and_then(|_| write_edit(self.edit, &state))
                .is_some();
        if opened {
            self.open = true;
            self.misses = 0;
            self.last = state;
            Opening::Open
        } else if self.missed() {
            Opening::Dead
        } else {
            Opening::Starting
        }
    }

    /// Give it the keyboard, but only take that from the overlay, never from another app.
    pub unsafe fn take_keyboard(&self, overlay: HWND) {
        if self.open && GetForegroundWindow() == overlay {
            let _ = SetForegroundWindow(self.host);
        }
    }

    /// Whether text or caret changed since the last call. `None` when the window died.
    pub unsafe fn changed(&mut self) -> Option<bool> {
        self.had_keyboard = GetForegroundWindow() == self.host;
        let Some(now) = read_edit(self.edit) else {
            return if self.missed() { None } else { Some(false) };
        };
        self.misses = 0;
        let changed = now != self.last;
        self.last = now;
        Some(changed)
    }

    /// The window died or hangs: take the keyboard back if it was typing until now.
    pub unsafe fn abandon(mut self, overlay: HWND) {
        let had_keyboard = self.had_keyboard;
        self.close(overlay);
        if had_keyboard && GetForegroundWindow() != overlay {
            let _ = SetForegroundWindow(overlay);
        }
    }

    pub unsafe fn next_command(&self) -> Option<Command> {
        ask(self.host, MSG_TAKE, 0, 0).and_then(Command::unpack)
    }

    /// Stop typing and hand the keyboard back to the overlay.
    pub unsafe fn close(&mut self, overlay: HWND) {
        if std::mem::take(&mut self.open) {
            if GetForegroundWindow() == self.host {
                let _ = SetForegroundWindow(overlay);
            }
            // Does not wait, yet keeps its order with a later `MSG_OPEN`.
            let _ = SendNotifyMessageW(self.host, MSG_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

impl Drop for NoteInput {
    fn drop(&mut self) {
        // A window that was still starting leaves by itself once the overlay is gone.
        if !self.host.0.is_null() {
            unsafe {
                let _ = PostMessageW(self.host, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }
}

// ---- The typing window itself ----

thread_local! {
    static OWNER: Cell<HWND> = Cell::new(HWND::default());
    static EDIT: Cell<HWND> = Cell::new(HWND::default());
    static EDIT_PROC: Cell<isize> = const { Cell::new(0) };
    static ACCEPT: Cell<bool> = const { Cell::new(false) };
    static COMPOSING: Cell<bool> = const { Cell::new(false) };
    static QUEUE: RefCell<VecDeque<Command>> = const { RefCell::new(VecDeque::new()) };
}

fn push(cmd: Command) {
    QUEUE.with_borrow_mut(|q| q.push_back(cmd));
}

/// Runs until the overlay closes it or disappears.
pub unsafe fn run(token: &str, owner: HWND) {
    OWNER.set(owner);
    let Ok(module) = GetModuleHandleW(None) else {
        return;
    };
    let class = WNDCLASSW {
        lpfnWndProc: Some(host_proc),
        hInstance: module.into(),
        lpszClassName: CLASS,
        ..Default::default()
    };
    RegisterClassW(&class);
    let title: Vec<u16> = token.encode_utf16().chain([0]).collect();
    // Off-screen, but visible: Windows only gives the keyboard to visible windows.
    let Ok(host) = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        CLASS,
        PCWSTR(title.as_ptr()),
        WS_POPUP | WS_CLIPCHILDREN,
        OFFSCREEN,
        OFFSCREEN,
        260,
        90,
        None,
        None,
        module,
        None,
    ) else {
        return;
    };
    let _ = ShowWindow(host, SW_SHOWNOACTIVATE);
    SetTimer(host, 1, 500, None);
    let mut msg = MSG::default();
    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

unsafe extern "system" fn host_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            let style = WS_CHILD | WS_VISIBLE | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL) as u32);
            let edit = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("EDIT"),
                PCWSTR::null(),
                style,
                0,
                0,
                260,
                90,
                hwnd,
                None,
                None,
                None,
            );
            let Ok(edit) = edit else {
                return LRESULT(-1);
            };
            EDIT.set(edit);
            EDIT_PROC.set(SetWindowLongPtrW(edit, GWLP_WNDPROC, edit_proc as *const () as isize));
            LRESULT(0)
        }
        WM_SETFOCUS => {
            let _ = SetFocus(EDIT.get());
            LRESULT(0)
        }
        MSG_EDIT => LRESULT(EDIT.get().0 as isize),
        MSG_OPEN => {
            QUEUE.with_borrow_mut(|q| q.clear());
            COMPOSING.set(false);
            ACCEPT.set(true);
            let _ = MoveWindow(EDIT.get(), 0, 0, wp.0 as i32, 90, false);
            LRESULT(1)
        }
        MSG_CLOSE => {
            ACCEPT.set(false);
            if GetForegroundWindow() == hwnd {
                let _ = SetForegroundWindow(OWNER.get());
            }
            LRESULT(1)
        }
        MSG_TAKE => {
            let next = QUEUE.with_borrow_mut(|q| q.pop_front());
            LRESULT(next.map_or(0, Command::pack))
        }
        WM_TIMER => {
            if !IsWindow(OWNER.get()).as_bool() {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn edit_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let down = |vk: u16| GetKeyState(vk as i32) < 0;
    match msg {
        WM_IME_STARTCOMPOSITION => COMPOSING.set(true),
        WM_IME_ENDCOMPOSITION | WM_KILLFOCUS => COMPOSING.set(false),
        WM_MOUSEWHEEL => {
            push(Command::Wheel((wp.0 >> 16) as u16 as i16));
            return LRESULT(0);
        }
        // After Enter, late keys must not land in a note that is already finished.
        WM_KEYDOWN | WM_CHAR | WM_PASTE if !ACCEPT.get() => return LRESULT(0),
        WM_KEYDOWN if !COMPOSING.get() => {
            let vk = wp.0 as u16;
            if vk == VK_ESCAPE.0 || (vk == VK_RETURN.0 && !down(VK_SHIFT.0)) {
                ACCEPT.set(false);
                push(Command::Commit);
                // Only the program the user is typing in may pass the keyboard on.
                let mut pid = 0;
                GetWindowThreadProcessId(OWNER.get(), Some(&mut pid));
                let _ = AllowSetForegroundWindow(pid);
                return LRESULT(0);
            }
            if vk == b'Z' as u16 && down(VK_CONTROL.0) {
                push(if down(VK_SHIFT.0) { Command::Redo } else { Command::Undo });
                return LRESULT(0);
            }
            if vk == b'A' as u16 && down(VK_CONTROL.0) {
                SendMessageW(hwnd, EM_SETSEL, WPARAM(0), LPARAM(-1));
                return LRESULT(0);
            }
        }
        // Control characters of the keys handled above.
        WM_CHAR if !COMPOSING.get() && matches!(wp.0, 0x01 | 0x1A | 0x1B) => return LRESULT(0),
        _ => {}
    }
    let original: WNDPROC = std::mem::transmute(EDIT_PROC.get());
    CallWindowProcW(original, hwnd, msg, wp, lp)
}

#[cfg(test)]
#[path = "note_input_checks.rs"]
pub mod checks;
