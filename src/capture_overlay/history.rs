//! History of committed annotation edits only. Text edit and OCR own separate undo paths.
use crate::annotations::AnnotationItem;
use std::mem;

type Snapshot = Vec<AnnotationItem>;
const LIMIT: usize = 64;

#[derive(Default)]
pub(super) struct AnnotationHistory {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

impl AnnotationHistory {
    pub(super) fn undo_count(&self) -> usize {
        self.undo.len()
    }

    pub(super) fn redo_count(&self) -> usize {
        self.redo.len()
    }

    pub(super) fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    pub(super) fn record(&mut self, before: Snapshot, current: &[AnnotationItem]) {
        if before == current {
            return;
        }
        if self.undo.len() >= LIMIT {
            self.undo.remove(0);
        }
        self.undo.push(before);
        self.redo.clear();
    }

    pub(super) fn undo(&mut self, current: &mut Snapshot) -> bool {
        Self::transfer(&mut self.undo, &mut self.redo, current)
    }

    pub(super) fn redo(&mut self, current: &mut Snapshot) -> bool {
        Self::transfer(&mut self.redo, &mut self.undo, current)
    }

    fn transfer(from: &mut Vec<Snapshot>, to: &mut Vec<Snapshot>, current: &mut Snapshot) -> bool {
        let Some(next) = from.pop() else {
            return false;
        };
        to.push(mem::replace(current, next));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_op_preserves_redo_and_moves_strokes_without_copying() {
        let mut history = AnnotationHistory::default();
        let mut current = vec![AnnotationItem::FreehandStroke {
            pts_local: vec![],
            rgb: 1,
            thick: 3,
            marker: false,
        }];
        let original = current.as_ptr();
        history.record(vec![], &current);
        assert!(history.undo(&mut current));
        assert!(current.is_empty());
        history.record(vec![], &current);
        assert_eq!((history.undo_count(), history.redo_count()), (0, 1));
        assert!(history.redo(&mut current));
        assert_eq!(original, current.as_ptr());
        assert!(!history.redo(&mut current));
        history.clear();
        assert!(!history.undo(&mut current));
        assert_eq!(current.len(), 1);
    }
}
