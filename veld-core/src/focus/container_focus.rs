//! ContainerFocus — Tab enters/exits group, arrows navigate within.

use crate::event::{KeyCode, KeyEvent};
use crate::group_chrome::ChildSlot;

use super::FocusStrategy;

/// Tab from outside enters group (focuses first child).
/// Tab from last child exits group (returns None for parent to handle).
/// Arrows navigate spatially within.
pub struct ContainerFocus;

impl ContainerFocus {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ContainerFocus {
    fn default() -> Self {
        Self::new()
    }
}

impl FocusStrategy for ContainerFocus {
    fn navigate(&self, key: &KeyEvent, current: usize, slots: &[ChildSlot]) -> Option<usize> {
        let n = slots.len();
        if n == 0 {
            return None;
        }
        match key.code() {
            KeyCode::Tab if !key.modifiers().shift() => {
                // Move to next; if past end, return None (exit group)
                for offset in 1..n {
                    let idx = (current + offset) % n;
                    if idx <= current {
                        return None; // wrapped = exit
                    }
                    if slots[idx].focusable() {
                        return Some(idx);
                    }
                }
                None
            }
            KeyCode::Tab | KeyCode::BackTab => {
                // Move to prev; if past start, return None (exit group)
                for offset in 1..n {
                    let idx = (current + n - offset) % n;
                    if idx >= current {
                        return None; // wrapped = exit
                    }
                    if slots[idx].focusable() {
                        return Some(idx);
                    }
                }
                None
            }
            _ => None,
        }
    }

    fn consumes_key(&self, key: &KeyEvent) -> bool {
        matches!(key.code(), KeyCode::Tab | KeyCode::BackTab)
    }
}
