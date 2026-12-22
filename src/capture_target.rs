//! Video selection at the overlay → hub → recorder boundary.
//! Screen coordinates are physical pixels, including negative virtual origins.
use std::num::NonZeroIsize;
use windows::Win32::Foundation::RECT;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SelectionTarget {
    Region,
    // Non-owning selection-time identity. Not a live or validated window.
    Window(NonZeroIsize),
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct VideoRequest {
    pub(crate) target: SelectionTarget,
    bounds_screen: RECT,
}

impl VideoRequest {
    pub(crate) fn new(bounds_screen: RECT, selected_window: Option<NonZeroIsize>) -> Self {
        Self {
            target: selected_window.map_or(SelectionTarget::Region, SelectionTarget::Window),
            bounds_screen,
        }
    }

    // C3: both intents deliberately use the old fixed desktop crop. A future
    // window source must verify identity before using any captured handle.
    pub(crate) fn fixed_region(self) -> RECT {
        match self.target {
            SelectionTarget::Region | SelectionTarget::Window(_) => self.bounds_screen,
        }
    }
}
