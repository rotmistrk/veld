//! PickerEntry — a single entry in a StatusPicker.

use std::any::Any;

/// An entry in the StatusPicker.
pub struct PickerEntry {
    key: Option<char>,
    label: String,
    command: u16,
    data: Option<Box<dyn Any + Send>>,
    children: Vec<PickerEntry>,
}

impl PickerEntry {
    pub fn new(label: impl Into<String>, command: u16) -> Self {
        Self {
            key: None,
            label: label.into(),
            command,
            data: None,
            children: Vec::new(),
        }
    }

    pub fn with_key(mut self, key: char) -> Self {
        self.key = Some(key);
        self
    }

    pub fn with_data(mut self, data: impl Any + Send + 'static) -> Self {
        self.data = Some(Box::new(data));
        self
    }

    pub fn with_children(mut self, children: Vec<PickerEntry>) -> Self {
        self.children = children;
        self
    }

    pub fn key(&self) -> Option<char> {
        self.key
    }
    pub fn label(&self) -> &str {
        &self.label
    }
    pub fn command(&self) -> u16 {
        self.command
    }
    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }
    pub fn children(&self) -> &[PickerEntry] {
        &self.children
    }

    pub fn take_children(&mut self) -> Vec<PickerEntry> {
        std::mem::take(&mut self.children)
    }

    pub fn restore_children(&mut self, children: Vec<PickerEntry>) {
        self.children = children;
    }

    pub fn take_data(&mut self) -> Option<Box<dyn Any + Send>> {
        self.data.take()
    }
}
