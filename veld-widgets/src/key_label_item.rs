//! KeyLabelItem — key binding with optional visible label.

use std::any::Any;

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyEvent, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;

use crate::sat_u16;
use crate::status_item_content::{PendingEmit, StatusItemContent};

/// A status item that matches a key and emits a command.
pub struct KeyLabelItem {
    key: KeyEvent,
    command: u16,
    data: Option<u16>,
    label_text: String,
    pending: Option<PendingEmit>,
}

impl KeyLabelItem {
    pub fn new(key: KeyEvent, command: u16, label: impl Into<String>) -> Self {
        Self {
            key,
            command,
            data: None,
            label_text: label.into(),
            pending: None,
        }
    }

    pub fn hidden(key: KeyEvent, command: u16) -> Self {
        Self {
            key,
            command,
            data: None,
            label_text: String::new(),
            pending: None,
        }
    }

    pub fn hidden_with_data(key: KeyEvent, command: u16, data: u16) -> Self {
        Self {
            key,
            command,
            data: Some(data),
            label_text: String::new(),
            pending: None,
        }
    }
}

impl LeafContent for KeyLabelItem {
    fn draw(&mut self, buf: &mut dyn Drawable, _size: Size, _focused: bool) {
        if !self.label_text.is_empty() {
            buf.print(Point::new(0, 0), &self.label_text);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        let Event::Key(key) = event else {
            return HandleResult::Ignored;
        };
        if *key != self.key {
            return HandleResult::Ignored;
        }
        let payload: Option<Box<dyn Any + Send>> = self.data.map(|d| Box::new(d) as Box<dyn Any + Send>);
        self.pending = Some(PendingEmit::new(self.command, payload));
        HandleResult::Consumed
    }

    fn size_hint(&self) -> SizeHint {
        let w = sat_u16(self.label_text.len());
        SizeHint::new(
            Size::new(w, 1),
            Size::new(w, 1),
            Some(Size::new(w, 1)),
            Stretch::default(),
        )
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::new(false, true, false, false)
    }
}

impl StatusItemContent for KeyLabelItem {
    fn take_pending(&mut self) -> Option<PendingEmit> {
        self.pending.take()
    }
}
