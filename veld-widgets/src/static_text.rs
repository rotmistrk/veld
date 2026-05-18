//! StaticText — a simple LeafContent that renders fixed text.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;

use crate::sat_u16;

/// Displays fixed text lines. Not focusable, ignores all events.
pub struct StaticText {
    lines: Vec<String>,
}

impl StaticText {
    pub fn new(text: &str) -> Self {
        Self {
            lines: text.lines().map(String::from).collect(),
        }
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn set_text(&mut self, text: &str) {
        self.lines = text.lines().map(String::from).collect();
    }
}

impl LeafContent for StaticText {
    fn draw(&mut self, buf: &mut dyn Drawable, _size: Size, _focused: bool) {
        for (i, line) in self.lines.iter().enumerate() {
            buf.print(Point::new(0, sat_u16(i)), line);
        }
    }

    fn handle_event(&mut self, _event: &Event) -> HandleResult {
        HandleResult::Ignored
    }

    fn size_hint(&self) -> SizeHint {
        let w = self.lines.iter().map(|l| sat_u16(l.len())).max().unwrap_or(0);
        let h = sat_u16(self.lines.len());
        SizeHint::new(Size::new(w, h), Size::new(w, h), None, Stretch::new(1, 1))
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::new(false, false, false, false)
    }
}
