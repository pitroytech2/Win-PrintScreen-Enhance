use super::*;
use std::time::{Duration, Instant};

/// The real typing window, on its own thread instead of its own process.
pub fn in_thread(owner: HWND) -> NoteInput {
    let token = NoteInput::token(owner);
    let (name, raw) = (token.clone(), owner.0 as isize);
    std::thread::spawn(move || unsafe { run(&name, HWND(raw as *mut c_void)) });
    NoteInput::attach(&token)
}

#[test]
fn commands_survive_the_trip() {
    for cmd in [Command::Commit, Command::Undo, Command::Redo, Command::Wheel(120), Command::Wheel(-240)] {
        assert_eq!(Command::unpack(cmd.pack()), Some(cmd));
    }
    assert_eq!(Command::unpack(0), None);
}

unsafe fn message_window() -> HWND {
    let none = WINDOW_EX_STYLE(0);
    CreateWindowExW(none, w!("STATIC"), None, WS_POPUP, 0, 0, 1, 1, None, None, None, None).unwrap()
}

fn wait(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(8), "timed out: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn only_an_edit_inside_the_typing_window_is_trusted() {
    unsafe {
        let (host, stranger) = (message_window(), message_window());
        let none = WINDOW_EX_STYLE(0);
        let child = CreateWindowExW(none, w!("EDIT"), None, WS_CHILD, 0, 0, 1, 1, host, None, None, None);
        assert!(is_own_child(host, child.unwrap()));
        assert!(!is_own_child(host, stranger));
        assert!(!is_own_child(host, HWND::default()));
        for hwnd in [host, stranger] {
            DestroyWindow(hwnd).unwrap();
        }
    }
}

#[test]
fn one_slow_reply_is_forgiven_but_a_closed_window_is_not() {
    unsafe {
        let host = message_window();
        let mut link = NoteInput::attach("test");
        link.host = host;
        assert_eq!([link.missed(), link.missed(), link.missed()], [false, false, true]);
        link.misses = 0;
        DestroyWindow(host).unwrap();
        assert!(link.missed());
    }
}

/// Across a real process border. Set SS_EXE to a built EXE; no keyboard focus is taken.
#[test]
#[ignore = "starts the built EXE as the typing window"]
fn typing_window_works_across_processes() {
    let Ok(exe) = std::env::var("SS_EXE") else {
        return;
    };
    unsafe {
        let owner = message_window();
        let token = NoteInput::token(owner);
        let start = Instant::now();
        let mut child = std::process::Command::new(exe)
            .args([ARG, &token, &(owner.0 as isize).to_string()])
            .spawn()
            .unwrap();
        let mut link = NoteInput::attach(&token);
        let state = EditState { text: "cũ".encode_utf16().collect(), sel: (2, 2) };
        wait("window opens", || link.try_open(state.clone(), 260) == Opening::Open);
        println!("typing window ready after {:?}", start.elapsed());
        assert_eq!(read_edit(link.edit()), Some(state));
        for unit in " tiếng Việt".encode_utf16() {
            PostMessageW(link.edit(), WM_CHAR, WPARAM(unit as usize), LPARAM(1)).unwrap();
        }
        let expected: Vec<u16> = "cũ tiếng Việt".encode_utf16().collect();
        wait("text arrives", || read_edit(link.edit()).is_some_and(|s| s.text == expected));
        assert_eq!(link.changed(), Some(true));
        assert_eq!(link.changed(), Some(false));
        assert!(undo_edit(link.edit()));
        PostMessageW(link.edit(), WM_KEYDOWN, WPARAM(VK_RETURN.0 as usize), LPARAM(1)).unwrap();
        wait("Enter arrives", || link.next_command() == Some(Command::Commit));
        // A second note reuses the window and must not see the first one's text or keys.
        link.close(owner);
        let second = EditState { text: "mới".encode_utf16().collect(), sel: (0, 3) };
        assert_eq!(link.try_open(second.clone(), 260), Opening::Open);
        assert_eq!(read_edit(link.edit()), Some(second));
        assert_eq!(link.next_command(), None);
        // The window must leave with its overlay, even when nobody closes it.
        DestroyWindow(owner).unwrap();
        wait("process exits", || child.try_wait().unwrap().is_some());
    }
}
