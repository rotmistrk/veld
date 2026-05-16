//! InputLine — a single-line text editor LeafContent.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use crate::selectable::Selectable;
use crate::text_nav::{next_char_boundary, next_word_boundary, prev_char_boundary, prev_word_boundary};

/// Single-line text input widget.
pub struct InputLine {
    text: String,
    cursor: usize,
    scroll_offset: usize,
    echo_char: Option<char>,
    selection_anchor: Option<usize>,
    clipboard: String,
}

impl InputLine {
    pub fn new() -> Self {
        Self::with_text("")
    }

    pub fn with_text(text: &str) -> Self {
        Self {
            cursor: text.len(),
            text: text.to_string(),
            scroll_offset: 0,
            echo_char: None,
            selection_anchor: None,
            clipboard: String::new(),
        }
    }

    pub fn with_echo_char(mut self, ch: char) -> Self {
        self.echo_char = Some(ch);
        self
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn set_cursor(&mut self, pos: usize) {
        self.cursor = pos.min(self.text.len());
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor = self.text.len();
        self.selection_anchor = None;
    }

    fn sel_range(&self) -> Option<(usize, usize)> {
        self.selection_anchor.map(|a| (a.min(self.cursor), a.max(self.cursor)))
    }

    fn move_to(&mut self, pos: usize, extend: bool) {
        if extend && self.selection_anchor.is_none() {
            self.selection_anchor = Some(self.cursor);
        } else if !extend {
            self.selection_anchor = None;
        }
        self.cursor = pos;
    }

    fn ensure_cursor_visible(&mut self, width: usize) {
        if width == 0 {
            return;
        }
        if self.cursor < self.scroll_offset {
            self.scroll_offset = self.cursor;
        }
        if self.text[self.scroll_offset..self.cursor].chars().count() >= width {
            let mut off = self.scroll_offset;
            while self.text[off..self.cursor].chars().count() >= width {
                off += self.text[off..].chars().next().map_or(1, char::len_utf8);
            }
            self.scroll_offset = off;
        }
    }

    fn visible_text(&self, width: usize) -> String {
        self.text[self.scroll_offset..].chars().take(width).collect()
    }

    fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        let code = key.code();
        let mods = key.modifiers();
        let shift = mods.shift();
        if mods.ctrl() && !mods.alt() {
            return self.handle_ctrl(code, shift);
        }
        if mods.alt() {
            return HandleResult::Ignored;
        }
        match code {
            KeyCode::Char(c) => {
                if self.selection_anchor.is_some() {
                    self.delete_selection();
                }
                self.text.insert(self.cursor, c);
                self.cursor += c.len_utf8();
            }
            KeyCode::Backspace if self.selection_anchor.is_some() => self.delete_selection(),
            KeyCode::Backspace if self.cursor > 0 => {
                let p = prev_char_boundary(&self.text, self.cursor);
                self.text.drain(p..self.cursor);
                self.cursor = p;
            }
            KeyCode::Delete if self.selection_anchor.is_some() => self.delete_selection(),
            KeyCode::Delete if self.cursor < self.text.len() => {
                let n = next_char_boundary(&self.text, self.cursor);
                self.text.drain(self.cursor..n);
            }
            KeyCode::Left | KeyCode::Right => self.move_to(self.nav_pos(code), shift),
            KeyCode::Home => self.move_to(0, shift),
            KeyCode::End => self.move_to(self.text.len(), shift),
            _ => return HandleResult::Ignored,
        }
        HandleResult::Consumed
    }

    fn nav_pos(&self, code: KeyCode) -> usize {
        match code {
            KeyCode::Left if self.cursor > 0 => prev_char_boundary(&self.text, self.cursor),
            KeyCode::Right if self.cursor < self.text.len() => next_char_boundary(&self.text, self.cursor),
            _ => self.cursor,
        }
    }

    #[rustfmt::skip]
    fn handle_ctrl(&mut self, code: KeyCode, shift: bool) -> HandleResult {
        match code {
            KeyCode::Char('a') if !shift => self.select_all(),
            KeyCode::Char('c') => self.clipboard = Selectable::copy(self),
            KeyCode::Char('x') => self.clipboard = self.cut(),
            KeyCode::Char('v') => { let t = self.clipboard.clone(); self.paste(&t); }
            KeyCode::Char('e') => self.move_to(self.text.len(), shift),
            KeyCode::Char('u') => { self.text.drain(..self.cursor); self.cursor = 0; self.selection_anchor = None; }
            KeyCode::Char('k') => { self.text.truncate(self.cursor); self.selection_anchor = None; }
            KeyCode::Char('w') => {
                let b = prev_word_boundary(&self.text, self.cursor);
                self.text.drain(b..self.cursor);
                self.cursor = b;
                self.selection_anchor = None;
            }
            KeyCode::Left => self.move_to(prev_word_boundary(&self.text, self.cursor), shift),
            KeyCode::Right => self.move_to(next_word_boundary(&self.text, self.cursor), shift),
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

impl Selectable for InputLine {
    fn selection(&self) -> Option<(usize, usize)> {
        self.sel_range()
    }

    fn select_range(&mut self, start: usize, end: usize) {
        self.selection_anchor = Some(start.min(self.text.len()));
        self.cursor = end.min(self.text.len());
    }

    fn clear_selection(&mut self) {
        self.selection_anchor = None;
    }

    fn selected_text(&self) -> &str {
        match self.sel_range() {
            Some((s, e)) => &self.text[s..e],
            None => "",
        }
    }

    fn delete_selection(&mut self) {
        if let Some((s, e)) = self.sel_range() {
            self.text.drain(s..e);
            self.cursor = s;
            self.selection_anchor = None;
        }
    }

    fn cut(&mut self) -> String {
        let t = self.selected_text().to_string();
        self.delete_selection();
        t
    }

    fn copy(&self) -> String {
        self.selected_text().to_string()
    }

    fn paste(&mut self, text: &str) {
        self.delete_selection();
        self.text.insert_str(self.cursor, text);
        self.cursor += text.len();
    }

    fn select_all(&mut self) {
        self.selection_anchor = Some(0);
        self.cursor = self.text.len();
    }
}

impl LeafContent for InputLine {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        let w = size.w() as usize;
        self.ensure_cursor_visible(w);
        if let Some(echo) = self.echo_char {
            let count = self.text[self.scroll_offset..].chars().take(w).count();
            buf.print(Point::new(0, 0), &echo.to_string().repeat(count));
            return;
        }
        let visible = self.visible_text(w);
        if let Some((ss, se)) = self.sel_range() {
            let vs = self.scroll_offset;
            let hs = ss.max(vs).saturating_sub(vs);
            let he = se.min(vs + visible.len()).saturating_sub(vs);
            if hs < he && hs < visible.len() {
                buf.set_style(StyleId::DEFAULT);
                buf.print(Point::new(0, 0), &visible[..hs]);
                buf.set_style(StyleId::SELECTION);
                buf.print(Point::new(hs as u16, 0), &visible[hs..he]);
                buf.set_style(StyleId::DEFAULT);
                buf.print(Point::new(he as u16, 0), &visible[he..]);
                return;
            }
        }
        buf.print(Point::new(0, 0), &visible);
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => self.handle_key(key),
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        let w = self.text.chars().count().max(20) as u16;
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
