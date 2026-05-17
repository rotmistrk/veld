//! FocusStrategy — configurable focus navigation for groups.

use crate::event::KeyEvent;
use crate::group_chrome::ChildSlot;

/// Determines how focus-navigation keys are handled within a group.
pub trait FocusStrategy: Send {
    /// Handle a focus-navigation key. Returns the new focused index,
    /// or None if the key is not a focus key for this strategy.
    fn navigate(&self, key: &KeyEvent, current: usize, slots: &[ChildSlot]) -> Option<usize>;

    /// Whether this strategy consumes the given key (prevents delivery to child).
    fn consumes_key(&self, key: &KeyEvent) -> bool;
}
