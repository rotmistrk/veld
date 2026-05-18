//! NavKeys — configurable navigation keys for StatusPicker.

use veld_core::event::KeyCode;

/// Navigation key configuration for StatusPicker.
pub struct NavKeys {
    next: KeyCode,
    prev: KeyCode,
    up: KeyCode,
    confirm: KeyCode,
    cancel: KeyCode,
}

impl NavKeys {
    pub fn new() -> Self {
        Self {
            next: KeyCode::Right,
            prev: KeyCode::Left,
            up: KeyCode::Backspace,
            confirm: KeyCode::Enter,
            cancel: KeyCode::Esc,
        }
    }

    pub fn with_cancel(mut self, key: KeyCode) -> Self {
        self.cancel = key;
        self
    }
    pub fn with_next(mut self, key: KeyCode) -> Self {
        self.next = key;
        self
    }
    pub fn with_prev(mut self, key: KeyCode) -> Self {
        self.prev = key;
        self
    }
    pub fn with_up(mut self, key: KeyCode) -> Self {
        self.up = key;
        self
    }
    pub fn with_confirm(mut self, key: KeyCode) -> Self {
        self.confirm = key;
        self
    }

    pub fn next(&self) -> KeyCode {
        self.next
    }
    pub fn prev(&self) -> KeyCode {
        self.prev
    }
    pub fn up(&self) -> KeyCode {
        self.up
    }
    pub fn confirm(&self) -> KeyCode {
        self.confirm
    }
    pub fn cancel(&self) -> KeyCode {
        self.cancel
    }
}

impl Default for NavKeys {
    fn default() -> Self {
        Self::new()
    }
}
