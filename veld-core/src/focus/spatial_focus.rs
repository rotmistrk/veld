//! SpatialFocus — arrow keys move focus to nearest neighbor in that direction.

use crate::event::{KeyCode, KeyEvent};
use crate::group_chrome::ChildSlot;

use super::FocusStrategy;

/// Arrow keys move focus to the nearest focusable child in the pressed direction.
/// Tab/Shift+Tab still work as linear fallback.
pub struct SpatialFocus;

impl SpatialFocus {
    pub fn new() -> Self {
        Self
    }

    fn find_nearest(&self, direction: KeyCode, current: usize, slots: &[ChildSlot]) -> Option<usize> {
        let cur = slots.get(current)?;
        let cx = cur.origin().x() as i32 + cur.size().w() as i32 / 2;
        let cy = cur.origin().y() as i32 + cur.size().h() as i32 / 2;

        let mut best: Option<(usize, i32)> = None;

        for (i, slot) in slots.iter().enumerate() {
            if i == current || !slot.focusable() {
                continue;
            }
            let sx = slot.origin().x() as i32 + slot.size().w() as i32 / 2;
            let sy = slot.origin().y() as i32 + slot.size().h() as i32 / 2;
            let dx = sx - cx;
            let dy = sy - cy;

            let valid = match direction {
                KeyCode::Up => dy < 0,
                KeyCode::Down => dy > 0,
                KeyCode::Left => dx < 0,
                KeyCode::Right => dx > 0,
                _ => false,
            };
            if !valid {
                continue;
            }
            let dist = dx * dx + dy * dy;
            if best.is_none_or(|(_, d)| dist < d) {
                best = Some((i, dist));
            }
        }
        best.map(|(i, _)| i)
    }
}

impl Default for SpatialFocus {
    fn default() -> Self {
        Self::new()
    }
}

impl FocusStrategy for SpatialFocus {
    fn navigate(&self, key: &KeyEvent, current: usize, slots: &[ChildSlot]) -> Option<usize> {
        match key.code() {
            KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right => {
                self.find_nearest(key.code(), current, slots)
            }
            KeyCode::Tab if !key.modifiers().shift() => {
                // Linear fallback
                let n = slots.len();
                let mut idx = current;
                for _ in 0..n {
                    idx = (idx + 1) % n;
                    if slots[idx].focusable() {
                        return Some(idx);
                    }
                }
                None
            }
            KeyCode::Tab | KeyCode::BackTab => {
                let n = slots.len();
                let mut idx = current;
                for _ in 0..n {
                    idx = (idx + n - 1) % n;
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
        matches!(
            key.code(),
            KeyCode::Tab | KeyCode::BackTab | KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right
        )
    }
}
