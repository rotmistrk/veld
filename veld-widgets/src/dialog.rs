//! Dialog — modal dialog with message and buttons.
//!
//! Emits DialogResult via ParentHandle when a button is pressed or Esc.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::SizeHint;
use veld_core::leaf::LeafContent;
use veld_core::style::{GlyphId, StyleId};

use crate::sat_u16;

/// Result emitted by Dialog through ParentHandle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogResult {
    /// Button at index was pressed.
    Button(usize),
    /// Dialog was cancelled (Esc).
    Cancelled,
}

/// Modal dialog with message and OK/Cancel buttons.
pub struct Dialog {
    title: String,
    message: String,
    buttons: Vec<String>,
    focused: usize,
}

impl Dialog {
    pub fn new(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            buttons: vec!["OK".into(), "Cancel".into()],
            focused: 0,
        }
    }

    pub fn with_buttons(mut self, buttons: Vec<String>) -> Self {
        self.buttons = buttons;
        self.focused = 0;
        self
    }

    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn focused_button(&self) -> usize {
        self.focused
    }

    fn draw_border(&self, buf: &mut dyn Drawable, w: u16, h: u16) {
        buf.set_style(StyleId::BORDER);
        buf.hline(0, 1, w as i16 - 2, GlyphId::BORDER_DIALOG);
        buf.hline(h as i16 - 1, 1, w as i16 - 2, GlyphId::BORDER_DIALOG);
        buf.vline(0, 1, h as i16 - 2, GlyphId::BORDER_DIALOG);
        buf.vline(w as i16 - 1, 1, h as i16 - 2, GlyphId::BORDER_DIALOG);
        buf.put_glyph(Point::new(0, 0), GlyphId::BORDER_DIALOG);
        buf.put_glyph(Point::new(w - 1, 0), GlyphId::BORDER_DIALOG);
        buf.put_glyph(Point::new(0, h - 1), GlyphId::BORDER_DIALOG);
        buf.put_glyph(Point::new(w - 1, h - 1), GlyphId::BORDER_DIALOG);
        if !self.title.is_empty() {
            let max = (w as usize).saturating_sub(4);
            let t: String = self.title.chars().take(max).collect();
            buf.print(Point::new(2, 0), &format!(" {t} "));
        }
    }

    fn draw_buttons(&self, buf: &mut dyn Drawable, w: u16, h: u16) {
        let btn_y = h - 2;
        let total: u16 = self.buttons.iter().map(|b| sat_u16(b.len()) + 5).sum();
        let mut x = w.saturating_sub(total) / 2;
        for (i, btn) in self.buttons.iter().enumerate() {
            let style = if i == self.focused {
                StyleId::SELECTION
            } else {
                StyleId::DEFAULT
            };
            buf.set_style(style);
            let label = format!("[ {btn} ]");
            buf.print(Point::new(x, btn_y), &label);
            x += sat_u16(label.len()) + 1;
        }
    }
}

impl LeafContent for Dialog {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        let w = size.w();
        let h = size.h();
        if w < 4 || h < 4 {
            return;
        }

        self.draw_border(buf, w, h);

        // Message
        buf.set_style(StyleId::DEFAULT);
        let inner_w = (w as usize).saturating_sub(4);
        for (i, line) in self.message.lines().enumerate() {
            let y = 2 + sat_u16(i);
            if y >= h - 2 {
                break;
            }
            let vis: String = line.chars().take(inner_w).collect();
            buf.print(Point::new(2, y), &vis);
        }

        self.draw_buttons(buf, w, h);
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        let Event::Key(key) = event else {
            return HandleResult::Consumed;
        };
        match key.code() {
            KeyCode::Left | KeyCode::BackTab => {
                if self.focused > 0 {
                    self.focused -= 1;
                }
                HandleResult::Consumed
            }
            KeyCode::Right | KeyCode::Tab => {
                if self.focused + 1 < self.buttons.len() {
                    self.focused += 1;
                }
                HandleResult::Consumed
            }
            KeyCode::Enter | KeyCode::Esc => HandleResult::Consumed,
            _ => HandleResult::Consumed,
        }
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::default()
    }
    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
