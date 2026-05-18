//! InlineEditor — generic inline text editing for row-based widgets.

use veld_core::event::{KeyCode, KeyEvent};

pub use crate::inline_edit_result::InlineEditResult;

/// Inline single-line editor embedded in a row.
pub struct InlineEditor {
    row: usize,
    buffer: String,
    cursor: usize,
    anchor: Option<usize>,
}

impl InlineEditor {
    pub fn new(row: usize, initial_text: &str) -> Self {
        let cursor = initial_text.len();
        Self {
            row,
            buffer: initial_text.to_owned(),
            cursor,
            anchor: None,
        }
    }

    pub fn new_selected(row: usize, initial_text: &str) -> Self {
        Self {
            row,
            buffer: initial_text.to_owned(),
            cursor: initial_text.len(),
            anchor: Some(0),
        }
    }

    pub fn row(&self) -> usize {
        self.row
    }
    pub fn buffer(&self) -> &str {
        &self.buffer
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn anchor(&self) -> Option<usize> {
        self.anchor
    }

    pub fn selection_range(&self) -> Option<(usize, usize)> {
        self.anchor.map(|a| {
            if a <= self.cursor {
                (a, self.cursor)
            } else {
                (self.cursor, a)
            }
        })
    }

    pub fn handle_key(&mut self, key: &KeyEvent) -> InlineEditResult {
        match key.code() {
            KeyCode::Enter | KeyCode::Tab => InlineEditResult::Commit(self.buffer.clone()),
            KeyCode::Esc => InlineEditResult::Cancel,
            KeyCode::Char(ch) => self.handle_char(ch),
            KeyCode::Backspace => self.handle_delete(true),
            KeyCode::Delete => self.handle_delete(false),
            KeyCode::Left | KeyCode::Right | KeyCode::Home | KeyCode::End => {
                self.handle_movement(key.code(), key.modifiers().shift())
            }
            _ => InlineEditResult::Continue,
        }
    }

    fn handle_char(&mut self, ch: char) -> InlineEditResult {
        self.delete_selection();
        self.buffer.insert(self.cursor, ch);
        self.cursor += ch.len_utf8();
        InlineEditResult::Continue
    }

    fn handle_delete(&mut self, before: bool) -> InlineEditResult {
        if !self.delete_selection() {
            if before {
                self.delete_before();
            } else {
                self.delete_at();
            }
        }
        InlineEditResult::Continue
    }

    fn handle_movement(&mut self, code: KeyCode, shift: bool) -> InlineEditResult {
        if shift {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
        } else {
            self.anchor = None;
        }
        match code {
            KeyCode::Left if self.cursor > 0 => self.cursor -= 1,
            KeyCode::Right if self.cursor < self.buffer.len() => self.cursor += 1,
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.buffer.len(),
            _ => {}
        }
        InlineEditResult::Continue
    }

    fn delete_selection(&mut self) -> bool {
        if let Some((start, end)) = self.selection_range() {
            if start != end {
                self.buffer.drain(start..end);
                self.cursor = start;
                self.anchor = None;
                return true;
            }
            self.anchor = None;
        }
        false
    }

    fn delete_before(&mut self) {
        if self.cursor > 0 {
            let prev = self.buffer[..self.cursor]
                .char_indices()
                .next_back()
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.buffer.drain(prev..self.cursor);
            self.cursor = prev;
        }
    }

    fn delete_at(&mut self) {
        if self.cursor < self.buffer.len() {
            let next = self.buffer[self.cursor..]
                .char_indices()
                .nth(1)
                .map(|(i, _)| self.cursor + i)
                .unwrap_or(self.buffer.len());
            self.buffer.drain(self.cursor..next);
        }
    }
}
