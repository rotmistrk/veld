//! ContextItem — generic label updated by a setter function.

use veld_core::event::Event;

use crate::gravity::Gravity;
use crate::status_action::StatusAction;
use crate::status_item::StatusItem;

/// A status item whose label is set externally (by app code reacting to events).
pub struct ContextItem {
    text: String,
    gravity: Gravity,
}

impl ContextItem {
    pub fn new(initial: impl Into<String>) -> Self {
        Self {
            text: initial.into(),
            gravity: Gravity::Right,
        }
    }

    pub fn gravity(mut self, g: Gravity) -> Self {
        self.gravity = g;
        self
    }

    /// Update the displayed text.
    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
    }

    /// Clear the displayed text.
    pub fn clear(&mut self) {
        self.text.clear();
    }
}

impl StatusItem for ContextItem {
    fn label(&self) -> &str {
        &self.text
    }
    fn gravity(&self) -> Gravity {
        self.gravity
    }

    fn handle_event(&mut self, _event: &Event) -> StatusAction {
        StatusAction::Ignored
    }
}
