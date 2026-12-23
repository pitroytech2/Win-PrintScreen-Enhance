//! Video selection at the overlay → hub → recorder boundary.
//! Screen coordinates are physical pixels, including negative virtual origins.
use std::num::NonZeroIsize;
use windows::Win32::{
    Foundation::{HWND, RECT},
    UI::WindowsAndMessaging::GetWindowThreadProcessId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WindowKey {
    id: NonZeroIsize,
    owner: (u32, u32),
}

impl WindowKey {
    pub(crate) fn from_snapshot(hwnd: isize, owner: (u32, u32)) -> Option<Self> {
        Some(Self { id: NonZeroIsize::new(hwnd)?, owner })
    }

    pub(crate) fn owner(hwnd: HWND) -> (u32, u32) {
        let mut pid = 0;
        let tid = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        (pid, tid)
    }

    pub(crate) fn hwnd(self) -> HWND {
        HWND(self.id.get() as *mut _)
    }

    pub(crate) fn valid(self) -> bool {
        self.owner.0 != 0 && self.owner.1 != 0 && Self::owner(self.hwnd()) == self.owner
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SelectionTarget {
    Region,
    // Non-owning selection-time identity. Not a live or validated window.
    Window(WindowKey),
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct VideoRequest {
    pub(crate) target: SelectionTarget,
    bounds_screen: RECT,
}

impl VideoRequest {
    pub(crate) fn new(
        bounds_screen: RECT,
        selected_window: Option<NonZeroIsize>,
        owner: (u32, u32),
    ) -> Self {
        Self {
            target: selected_window.map_or(SelectionTarget::Region, |id| {
                SelectionTarget::Window(WindowKey { id, owner })
            }),
            bounds_screen,
        }
    }

    pub(crate) fn bounds(self) -> RECT {
        self.bounds_screen
    }
}
