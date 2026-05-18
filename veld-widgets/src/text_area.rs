//! TextArea — read-only multi-line text display with scrolling.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use crate::sat_u16;

/// Read-only multi-line text display with vertical scrolling.
pub struct TextArea {
    lines: Vec<String>,
    scroll_offset: usize,
    height: u16,
    style: StyleId,
}

impl TextArea {
    pub fn new(text: &str) -> Self {
        let lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
        Self {
            lines,
            scroll_offset: 0,
            height: 1,
            style: StyleId::DEFAULT,
        }
    }

    pub fn from_lines(lines: Vec<String>) -> Self {
        Self {
            lines,
            scroll_offset: 0,
            height: 1,
            style: StyleId::DEFAULT,
        }
    }

    pub fn with_style(mut self, style: StyleId) -> Self {
        self.style = style;
        self
    }

    pub fn set_text(&mut self, text: &str) {
        self.lines = text.lines().map(|l| l.to_string()).collect();
        self.scroll_offset = 0;
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    fn max_scroll(&self) -> usize {
        self.lines.len().saturating_sub(self.height as usize)
    }
}

impl LeafContent for TextArea {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        self.height = size.h();
        buf.set_style(self.style);
        let visible_rows = self.height as usize;
        for i in 0..visible_rows {
            let line_idx = self.scroll_offset + i;
            if line_idx >= self.lines.len() {
                break;
            }
            buf.print(Point::new(0, sat_u16(i)), &self.lines[line_idx]);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        let Event::Key(key) = event else {
            return HandleResult::Ignored;
        };
        let h = self.height as usize;
        match key.code() {
            KeyCode::Up => {
                self.scroll_offset = self.scroll_offset.saturating_sub(1);
            }
            KeyCode::Down => {
                self.scroll_offset = (self.scroll_offset + 1).min(self.max_scroll());
            }
            KeyCode::PageUp => {
                self.scroll_offset = self.scroll_offset.saturating_sub(h);
            }
            KeyCode::PageDown => {
                self.scroll_offset = (self.scroll_offset + h).min(self.max_scroll());
            }
            KeyCode::Home => self.scroll_offset = 0,
            KeyCode::End => self.scroll_offset = self.max_scroll(),
            _ => return HandleResult::Ignored,
        }
        HandleResult::Consumed
    }

    fn size_hint(&self) -> SizeHint {
        let h = sat_u16(self.lines.len()).clamp(1, 20);
        SizeHint::new(Size::new(1, 1), Size::new(80, h), None, Stretch::new(1, 1))
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
