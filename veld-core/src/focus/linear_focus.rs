//! LinearFocus — Tab/Shift+Tab cycles focus in insertion order.

use crate::event::{KeyCode, KeyEvent};
use crate::group_chrome::ChildSlot;

use super::FocusStrategy;

/// Tab/Shift+Tab cycles through focusable children in order.
pub struct LinearFocus;

impl LinearFocus {
    pub fn new() -> Self {
        Self
    }
}

impl Default for LinearFocus {
    fn default() -> Self {
        Self::new()
    }
}

impl FocusStrategy for LinearFocus {
    fn navigate(&self, key: &KeyEvent, current: usize, slots: &[ChildSlot]) -> Option<usize> {
        let n = slots.len();
        if n == 0 {
            return None;
        }
        let forward = match (key.code(), key.modifiers().shift()) {
            (KeyCode::Tab, false) => true,
            (KeyCode::Tab, true) | (KeyCode::BackTab, _) => false,
            _ => return None,
        };
        let mut idx = current;
        for _ in 0..n {
            idx = if forward {
                (idx + 1) % n
            } else {
                (idx + n - 1) % n
            };
            if slots[idx].focusable() {
                return Some(idx);
            }
        }
        None
    }

    fn consumes_key(&self, key: &KeyEvent) -> bool {
        matches!(key.code(), KeyCode::Tab | KeyCode::BackTab)
    }
}
