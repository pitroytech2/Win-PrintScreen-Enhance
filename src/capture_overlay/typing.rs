//! Keyboard side of notes: our own hidden EDIT, or the normal-rights one when elevated.
use super::*;
use crate::note_input::{read_edit, write_edit, Command, EditState, NoteInput, Opening};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_LBUTTON, VK_RBUTTON};

pub(super) const TIMER_NOTE_INPUT: usize = 806;
/// About one frame, so typed letters appear without a visible delay.
const POLL_MS: u32 = 15;
/// Restarts allowed per overlay before staying with our own EDIT.
const MAX_FAILURES: u8 = 3;

/// Tests supply their own typing window: build machines run as administrator, and the test
/// program must never be started as one.
fn needs_typing_window() -> bool {
    !cfg!(test) && crate::win_integration::is_current_process_elevated()
}

impl OverlaySession {
    /// Start the typing window early, while the user is still aiming at the image.
    pub(super) fn prepare_note_input(&mut self) {
        if self.note_input.is_none()
            && self.note_input_failures < MAX_FAILURES
            && needs_typing_window()
        {
            self.note_input = Some(NoteInput::start(self.hwnd));
        }
    }

    /// The EDIT that currently holds the text.
    pub(super) fn editor(&self) -> HWND {
        match &self.note_input {
            Some(link) if link.is_open() => link.edit(),
            _ => self.text_edit_hwnd,
        }
    }

    pub(super) fn focus_editor(&self) {
        unsafe {
            match &self.note_input {
                Some(link) if link.is_open() => link.take_keyboard(self.hwnd),
                _ if !self.text_edit_hwnd.0.is_null() => {
                    let _ = SetFocus(self.text_edit_hwnd);
                }
                _ => {}
            }
        }
    }

    /// Called right after our own EDIT was filled for a new typing session.
    pub(super) fn open_note_input(&mut self) {
        self.prepare_note_input();
        if self.note_input.is_some() {
            unsafe {
                let _ = SetTimer(self.hwnd, TIMER_NOTE_INPUT, POLL_MS, None);
            }
            self.hand_over_text();
        }
    }

    /// Move text and caret from our EDIT to the normal-rights one, if it is ready.
    fn hand_over_text(&mut self) {
        let is_text = self
            .editing_annot_idx
            .and_then(|i| self.annotations.get(i))
            .is_some_and(|it| it.tool() == AnnotationTool::Text);
        let width = if is_text { TEXT_EDIT_W } else { BALLOON_EDIT_W };
        unsafe {
            let Some(state) = read_edit(self.text_edit_hwnd) else {
                return;
            };
            if let Some(link) = &mut self.note_input {
                match link.try_open(state, width) {
                    Opening::Open => link.take_keyboard(self.hwnd),
                    Opening::Starting => {}
                    Opening::Dead => self.replace_note_input(),
                }
            }
        }
    }

    /// Stop typing and give the keyboard back to the overlay.
    pub(super) fn leave_editor(&mut self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_CARET_BLINK);
            let _ = KillTimer(self.hwnd, TIMER_NOTE_INPUT);
            if let Some(link) = &mut self.note_input {
                link.close(self.hwnd);
            }
            if !self.hwnd.0.is_null() {
                let _ = SetFocus(self.hwnd);
            }
        }
    }

    /// Fetch what was typed since the last tick, then run the keys the overlay handles.
    pub(super) fn poll_note_input(&mut self) {
        if self.editing_annot_idx.is_none() || self.note_input.is_none() {
            unsafe {
                let _ = KillTimer(self.hwnd, TIMER_NOTE_INPUT);
            }
            return;
        }
        if !self.note_input.as_ref().is_some_and(|l| l.is_open()) {
            self.hand_over_text();
            return;
        }
        loop {
            // The key comes first: text typed before it is then already in the EDIT.
            let command = unsafe { self.note_input.as_ref().and_then(|l| l.next_command()) };
            match unsafe { self.note_input.as_mut().and_then(|l| l.changed()) } {
                None => return self.fall_back_to_own_editor(),
                Some(true) => self.pull_text_from_edit_hwnd(),
                Some(false) => {}
            }
            match command {
                None => break,
                Some(Command::Commit) => return self.commit_active_thinking_edit(),
                Some(Command::Undo) => unsafe { self.undo_note_or_mark() },
                Some(Command::Redo) => self.execute_post_action(PostBarBtnId::RedoAnnotation),
                Some(Command::Wheel(delta)) => self.on_mouse_wheel(delta),
            }
            // Any of these may have ended the typing session.
            if self.editing_annot_idx.is_none() || self.closing {
                return;
            }
        }
        // A click on the image moved the keyboard to the overlay: take it back.
        if !is_vk_down(VK_LBUTTON.0 as i32) && !is_vk_down(VK_RBUTTON.0 as i32) {
            self.focus_editor();
        }
    }

    /// Drop a dead typing window and start another one while tries are left.
    fn replace_note_input(&mut self) {
        if let Some(link) = self.note_input.take() {
            unsafe { link.abandon(self.hwnd) };
        }
        self.note_input_failures = self.note_input_failures.saturating_add(1);
        self.prepare_note_input();
    }

    /// The typing window died. Keep the text and go on with our own EDIT until a new one is up.
    fn fall_back_to_own_editor(&mut self) {
        self.replace_note_input();
        let text = self.editing_annot_idx.and_then(|i| self.annotations.get(i));
        if let Some(text) = text.and_then(|it| it.note_text()) {
            let text: Vec<u16> = text.replace('\n', "\r\n").encode_utf16().collect();
            let end = text.len() as u32;
            unsafe {
                let _ = write_edit(self.text_edit_hwnd, &EditState { text, sel: (end, end) });
            }
            // Setting the text already reported a caret at the start; read it again.
            self.pull_text_from_edit_hwnd();
        }
        self.focus_editor();
    }
}
