//! MessageItem — flash message with auto-dismiss timeout.

use veld_core::event::Event;

use crate::gravity::Gravity;
use crate::status_action::StatusAction;
use crate::status_item::StatusItem;

/// Displays a message that auto-clears after a timeout.
pub struct MessageItem {
    text: String,
    gravity: Gravity,
    timeout_ticks: u16,
    remaining: u16,
}

impl MessageItem {
    pub fn new(timeout_ticks: u16) -> Self {
        Self {
            text: String::new(),
            gravity: Gravity::Right,
            timeout_ticks,
            remaining: 0,
        }
    }

    pub fn gravity(mut self, g: Gravity) -> Self {
        self.gravity = g;
        self
    }

    /// Set a new message (resets timeout).
    pub fn set_message(&mut self, msg: impl Into<String>) {
        self.text = msg.into();
        self.remaining = self.timeout_ticks;
    }

    /// Clear the message immediately.
    pub fn clear(&mut self) {
        self.text.clear();
        self.remaining = 0;
    }
}

impl StatusItem for MessageItem {
    fn label(&self) -> &str {
        &self.text
    }
    fn gravity(&self) -> Gravity {
        self.gravity
    }

    fn handle_event(&mut self, _event: &Event) -> StatusAction {
        StatusAction::Ignored
    }

    fn tick(&mut self) {
        if self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 {
                self.text.clear();
            }
        }
    }
}
