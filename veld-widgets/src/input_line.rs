//! InputLine — a single-line text editor LeafContent.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;

use crate::text_nav::{next_char_boundary, next_word_boundary, prev_char_boundary, prev_word_boundary};

/// Single-line text input widget.
pub struct InputLine {
    text: String,
    cursor: usize,
    scroll_offset: usize,
    echo_char: Option<char>,
}

impl InputLine {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            cursor: 0,
            scroll_offset: 0,
            echo_char: None,
        }
    }

    pub fn with_text(text: &str) -> Self {
        let len = text.len();
        Self {
            text: text.to_string(),
            cursor: len,
            scroll_offset: 0,
            echo_char: None,
        }
    }

    pub fn with_echo_char(mut self, ch: char) -> Self {
        self.echo_char = Some(ch);
        self
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor = self.text.len();
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn set_cursor(&mut self, pos: usize) {
        self.cursor = pos.min(self.text.len());
    }

    fn ensure_cursor_visible(&mut self, width: usize) {
        if width == 0 {
            return;
        }
        if self.cursor < self.scroll_offset {
            self.scroll_offset = self.cursor;
        }
        let visible_chars = self.text[self.scroll_offset..self.cursor].chars().count();
        if visible_chars >= width {
            let mut offset = self.scroll_offset;
            loop {
                let count = self.text[offset..self.cursor].chars().count();
                if count < width {
                    break;
                }
                offset += self.text[offset..].chars().next().map_or(1, char::len_utf8);
            }
            self.scroll_offset = offset;
        }
    }

    fn visible_text(&self, width: usize) -> String {
        self.text[self.scroll_offset..].chars().take(width).collect()
    }

    fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        let code = key.code();
        let mods = key.modifiers();

        if mods.ctrl() && !mods.alt() {
            return self.handle_ctrl(code);
        }
        if mods.alt() {
            return HandleResult::Ignored;
        }

        match code {
            KeyCode::Char(c) => {
                self.text.insert(self.cursor, c);
                self.cursor += c.len_utf8();
            }
            KeyCode::Backspace => {
                if self.cursor > 0 {
                    let prev = prev_char_boundary(&self.text, self.cursor);
                    self.text.drain(prev..self.cursor);
                    self.cursor = prev;
                }
            }
            KeyCode::Delete => {
                if self.cursor < self.text.len() {
                    let next = next_char_boundary(&self.text, self.cursor);
                    self.text.drain(self.cursor..next);
                }
            }
            KeyCode::Left => {
                if self.cursor > 0 {
                    self.cursor = prev_char_boundary(&self.text, self.cursor);
                }
            }
            KeyCode::Right => {
                if self.cursor < self.text.len() {
                    self.cursor = next_char_boundary(&self.text, self.cursor);
                }
            }
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.text.len(),
            _ => return HandleResult::Ignored,
        }
        HandleResult::Consumed
    }

    fn handle_ctrl(&mut self, code: KeyCode) -> HandleResult {
        match code {
            KeyCode::Char('a') => self.cursor = 0,
            KeyCode::Char('e') => self.cursor = self.text.len(),
            KeyCode::Char('u') => {
                self.text.drain(..self.cursor);
                self.cursor = 0;
            }
            KeyCode::Char('k') => {
                self.text.truncate(self.cursor);
            }
            KeyCode::Char('w') => {
                let boundary = prev_word_boundary(&self.text, self.cursor);
                self.text.drain(boundary..self.cursor);
                self.cursor = boundary;
            }
            KeyCode::Left => {
                self.cursor = prev_word_boundary(&self.text, self.cursor);
            }
            KeyCode::Right => {
                self.cursor = next_word_boundary(&self.text, self.cursor);
            }
            _ => return HandleResult::Ignored,
        }
        HandleResult::Consumed
    }
}

impl Default for InputLine {
    fn default() -> Self {
        Self::new()
    }
}

impl LeafContent for InputLine {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        let w = size.w() as usize;
        self.ensure_cursor_visible(w);
        let display = if let Some(echo) = self.echo_char {
            let count = self.text[self.scroll_offset..].chars().take(w).count();
            echo.to_string().repeat(count)
        } else {
            self.visible_text(w)
        };
        buf.print(Point::new(0, 0), &display);
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => self.handle_key(key),
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        let w = (self.text.chars().count().max(20)) as u16;
        SizeHint::new(
            Size::new(1, 1),
            Size::new(w, 1),
            Some(Size::new(u16::MAX, 1)),
            Stretch::new(1, 0),
        )
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
