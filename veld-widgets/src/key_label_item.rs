//! KeyLabelItem — key binding with optional visible label.

use veld_core::event::{Event, KeyEvent};

use crate::gravity::Gravity;
use crate::status_action::StatusAction;
use crate::status_item::StatusItem;

/// A status item that matches a key and emits a command.
pub struct KeyLabelItem {
    key: KeyEvent,
    command: u16,
    data: Option<u16>,
    label_text: String,
    gravity: Gravity,
}

impl KeyLabelItem {
    pub fn new(key: KeyEvent, command: u16, label: impl Into<String>) -> Self {
        Self {
            key,
            command,
            data: None,
            label_text: label.into(),
            gravity: Gravity::Left,
        }
    }

    pub fn hidden(key: KeyEvent, command: u16) -> Self {
        Self {
            key,
            command,
            data: None,
            label_text: String::new(),
            gravity: Gravity::Left,
        }
    }

    pub fn with_data(key: KeyEvent, command: u16, data: u16) -> Self {
        Self {
            key,
            command,
            data: Some(data),
            label_text: String::new(),
            gravity: Gravity::Left,
        }
    }

    pub fn gravity(mut self, g: Gravity) -> Self {
        self.gravity = g;
        self
    }
}

impl StatusItem for KeyLabelItem {
    fn label(&self) -> &str {
        &self.label_text
    }
    fn gravity(&self) -> Gravity {
        self.gravity
    }

    fn handle_event(&mut self, event: &Event) -> StatusAction {
        let Event::Key(key) = event else {
            return StatusAction::Ignored;
        };
        if *key == self.key {
            let payload = self.data.map(|d| Box::new(d) as Box<dyn std::any::Any + Send>);
            return StatusAction::Emit(self.command, payload);
        }
        StatusAction::Ignored
    }
}
