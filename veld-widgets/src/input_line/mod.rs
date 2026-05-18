//! InputLine — a single-line text editor LeafContent.

mod complete;
mod keys;
mod leaf;
mod nav;
mod select;

use crate::completer::Completer;
use crate::completion::Completion;
use crate::history::History;

/// Single-line text input widget.
pub struct InputLine {
    pub(super) text: String,
    pub(super) cursor: usize,
    pub(super) scroll_offset: usize,
    pub(super) echo_char: Option<char>,
    pub(super) selection_anchor: Option<usize>,
    pub(super) clipboard: String,
    pub(super) history: Option<Box<dyn History>>,
    pub(super) history_index: Option<usize>,
    pub(super) stashed_text: String,
    pub(super) completer: Option<Box<dyn Completer>>,
    pub(super) completion_candidates: Vec<Completion>,
    pub(super) completion_index: Option<usize>,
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
            history: None,
            history_index: None,
            stashed_text: String::new(),
            completer: None,
            completion_candidates: Vec::new(),
            completion_index: None,
        }
    }

    pub fn with_echo_char(mut self, ch: char) -> Self {
        self.echo_char = Some(ch);
        self
    }

    /// Attach a history backend. Enables up/down navigation.
    pub fn with_history(mut self, history: Box<dyn History>) -> Self {
        self.history = Some(history);
        self
    }

    /// Attach a completion provider.
    pub fn with_completer(mut self, completer: Box<dyn Completer>) -> Self {
        self.completer = Some(completer);
        self
    }

    /// Access completer (if attached).
    pub fn completer(&self) -> Option<&dyn Completer> {
        self.completer.as_deref()
    }

    /// Access history (if attached).
    pub fn history(&self) -> Option<&dyn History> {
        self.history.as_deref()
    }

    /// Mutable access to history (if attached).
    pub fn history_mut(&mut self) -> Option<&mut (dyn History + '_)> {
        match &mut self.history {
            Some(h) => Some(h.as_mut()),
            None => None,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    pub fn set_cursor(&mut self, pos: usize) {
        self.cursor = pos.min(self.text.len());
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor = self.text.len();
        self.selection_anchor = None;
    }

    pub(super) fn sel_range(&self) -> Option<(usize, usize)> {
        self.selection_anchor.map(|a| (a.min(self.cursor), a.max(self.cursor)))
    }

    pub(super) fn move_to(&mut self, pos: usize, extend: bool) {
        if extend && self.selection_anchor.is_none() {
            self.selection_anchor = Some(self.cursor);
        } else if !extend {
            self.selection_anchor = None;
        }
        self.cursor = pos;
    }

    pub fn ensure_cursor_visible(&mut self, width: usize) {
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

    pub fn visible_text(&self, width: usize) -> String {
        self.text[self.scroll_offset..].chars().take(width).collect()
    }

    /// Select all text (for focus-gained behavior).
    pub fn select_all_text(&mut self) {
        if !self.text.is_empty() {
            self.selection_anchor = Some(0);
            self.cursor = self.text.len();
        }
    }
}

impl Default for InputLine {
    fn default() -> Self {
        Self::new()
    }
}
