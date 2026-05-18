//! CommandPalette — modal command input activated by ':'.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use crate::sat_u16;
use crate::InputLine;

/// A single-line command input that activates on ':' and deactivates on Escape/Enter.
pub struct CommandPalette {
    input: InputLine,
    active: bool,
    prompt: String,
}

impl CommandPalette {
    pub fn new(prompt: &str) -> Self {
        Self {
            input: InputLine::new(),
            active: false,
            prompt: prompt.to_string(),
        }
    }

    pub fn activate(&mut self) {
        self.active = true;
        self.input.set_text("");
    }

    pub fn deactivate(&mut self) {
        self.active = false;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn input(&self) -> &InputLine {
        &self.input
    }

    pub fn input_mut(&mut self) -> &mut InputLine {
        &mut self.input
    }

    /// Get the current text and deactivate.
    pub fn take_input(&mut self) -> String {
        self.active = false;
        let text = self.input.text().to_string();
        self.input.set_text("");
        text
    }
}

impl LeafContent for CommandPalette {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, focused: bool) {
        if !self.active {
            return;
        }
        buf.set_style(StyleId::DEFAULT);
        buf.print(Point::new(0, 0), &self.prompt);
        let offset = sat_u16(self.prompt.chars().count());
        let input_w = size.w().saturating_sub(offset) as usize;
        self.input.ensure_cursor_visible(input_w);
        let visible = self.input.visible_text(input_w);
        buf.print(Point::new(offset, 0), &visible);
        if focused {
            let cursor_col = offset as usize
                + self.input.text()[self.input.scroll_offset()..self.input.cursor()]
                    .chars()
                    .count();
            if cursor_col < size.w() as usize {
                buf.set_style(StyleId::CURSOR);
                let ch = self.input.text()[self.input.cursor()..].chars().next().unwrap_or(' ');
                buf.put_char(Point::new(sat_u16(cursor_col), 0), ch);
                buf.set_style(StyleId::DEFAULT);
            }
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        if !self.active {
            if let Event::Key(k) = event {
                if k.code() == KeyCode::Char(':') && !k.modifiers().ctrl() {
                    self.activate();
                    return HandleResult::Consumed;
                }
            }
            return HandleResult::Ignored;
        }
        if let Event::Key(k) = event {
            match k.code() {
                KeyCode::Esc => {
                    self.deactivate();
                    return HandleResult::Consumed;
                }
                KeyCode::Enter => return HandleResult::Consumed,
                _ => {}
            }
        }
        self.input.handle_event(event)
    }

    fn size_hint(&self) -> SizeHint {
        if self.active {
            SizeHint::new(
                Size::new(1, 1),
                Size::new(u16::MAX, 1),
                Some(Size::new(u16::MAX, 1)),
                Stretch::new(1, 0),
            )
        } else {
            SizeHint::new(
                Size::new(0, 0),
                Size::new(0, 0),
                Some(Size::new(0, 1)),
                Stretch::new(0, 0),
            )
        }
    }

    fn options(&self) -> ViewOptions {
        if self.active {
            ViewOptions::new(true, false, false, true)
        } else {
            ViewOptions::focusable()
        }
    }
}
