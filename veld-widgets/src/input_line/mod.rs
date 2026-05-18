//! InputLine — a single-line text editor LeafContent.

mod complete;
mod leaf;
mod nav;
mod select;

use veld_core::event::{HandleResult, KeyCode, KeyEvent};

use crate::completable::Completable;
use crate::completer::Completer;
use crate::completion::Completion;
use crate::history::History;
use crate::navigable::Navigable;
use crate::selectable::Selectable;
use crate::text_nav::{next_char_boundary, next_word_boundary, prev_char_boundary, prev_word_boundary};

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

    pub(super) fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        let code = key.code();
        let mods = key.modifiers();
        let shift = mods.shift();
        if mods.ctrl() && !mods.alt() {
            if self.is_completing() {
                self.dismiss_completions();
            }
            return self.handle_ctrl(code, shift);
        }
        if mods.alt() {
            return HandleResult::Ignored;
        }
        // Completion keys (highest priority)
        match code {
            KeyCode::Tab if self.is_completing() && shift => {
                self.prev_completion();
                return HandleResult::Consumed;
            }
            KeyCode::Tab if self.is_completing() => {
                self.next_completion();
                return HandleResult::Consumed;
            }
            KeyCode::Tab if !shift => {
                self.complete();
                return HandleResult::Consumed;
            }
            KeyCode::Enter if self.is_completing() => {
                self.accept_completion();
                return HandleResult::Consumed;
            }
            KeyCode::Esc if self.is_completing() => {
                self.dismiss_completions();
                return HandleResult::Consumed;
            }
            _ => {}
        }
        // Navigation keys
        match code {
            KeyCode::Up if self.history.is_some() => {
                self.navigate_up();
                return HandleResult::Consumed;
            }
            KeyCode::Down if self.history.is_some() => {
                self.navigate_down();
                return HandleResult::Consumed;
            }
            KeyCode::Esc if self.is_navigating() => {
                self.cancel_navigation();
                return HandleResult::Consumed;
            }
            KeyCode::Enter if self.is_navigating() => {
                self.history_index = None;
                self.stashed_text.clear();
                return HandleResult::Consumed;
            }
            _ => {}
        }
        // Typing dismisses completions
        if self.is_completing() {
            self.dismiss_completions();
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
                self.text.drain(b..self.cursor); self.cursor = b; self.selection_anchor = None;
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
