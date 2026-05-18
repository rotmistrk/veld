//! ContextItem — generic label updated from directed events.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;

use crate::sat_u16;
use crate::status_item_content::StatusItemContent;

/// Generic context label that updates from Command events.
pub struct ContextItem {
    text: String,
    update_command: u16,
}

impl ContextItem {
    pub fn new(initial: impl Into<String>, update_command: u16) -> Self {
        Self {
            text: initial.into(),
            update_command,
        }
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
    }
}

impl LeafContent for ContextItem {
    fn draw(&mut self, buf: &mut dyn Drawable, _size: Size, _focused: bool) {
        if !self.text.is_empty() {
            buf.print(Point::new(0, 0), &self.text);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        if let Event::Command { id, data } = event {
            if *id == self.update_command {
                if let Some(text) = data.as_ref().and_then(|d| d.downcast_ref::<String>()) {
                    self.text = text.clone();
                    return HandleResult::Consumed;
                }
            }
        }
        HandleResult::Ignored
    }

    fn size_hint(&self) -> SizeHint {
        let w = sat_u16(self.text.len());
        SizeHint::new(
            Size::new(w, 1),
            Size::new(w, 1),
            Some(Size::new(w, 1)),
            Stretch::default(),
        )
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::new(false, false, false, false)
    }
}

impl StatusItemContent for ContextItem {}
