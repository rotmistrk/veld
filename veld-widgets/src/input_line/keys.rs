//! Key event dispatch for InputLine.

use veld_core::event::{HandleResult, KeyCode, KeyEvent};

use super::InputLine;
use crate::completable::Completable;
use crate::navigable::Navigable;
use crate::selectable::Selectable;
use crate::text_nav::{next_char_boundary, next_word_boundary, prev_char_boundary, prev_word_boundary};

impl InputLine {
    pub(crate) fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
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
        if let Some(r) = self.handle_completion_key(code, shift) {
            return r;
        }
        if let Some(r) = self.handle_history_key(code) {
            return r;
        }
        if self.is_completing() {
            self.dismiss_completions();
        }
        self.handle_editing_key(code, shift)
    }

    fn handle_completion_key(&mut self, code: KeyCode, shift: bool) -> Option<HandleResult> {
        match code {
            KeyCode::Tab if self.is_completing() && shift => {
                self.prev_completion();
                Some(HandleResult::Consumed)
            }
            KeyCode::Tab if self.is_completing() => {
                self.next_completion();
                Some(HandleResult::Consumed)
            }
            KeyCode::Tab if !shift => {
                self.complete();
                Some(HandleResult::Consumed)
            }
            KeyCode::Enter if self.is_completing() => {
                self.accept_completion();
                Some(HandleResult::Consumed)
            }
            KeyCode::Esc if self.is_completing() => {
                self.dismiss_completions();
                Some(HandleResult::Consumed)
            }
            _ => None,
        }
    }

    fn handle_history_key(&mut self, code: KeyCode) -> Option<HandleResult> {
        match code {
            KeyCode::Up if self.history.is_some() => {
                self.navigate_up();
                Some(HandleResult::Consumed)
            }
            KeyCode::Down if self.history.is_some() => {
                self.navigate_down();
                Some(HandleResult::Consumed)
            }
            KeyCode::Esc if self.is_navigating() => {
                self.cancel_navigation();
                Some(HandleResult::Consumed)
            }
            KeyCode::Enter if self.is_navigating() => {
                self.history_index = None;
                self.stashed_text.clear();
                Some(HandleResult::Consumed)
            }
            _ => None,
        }
    }

    fn handle_editing_key(&mut self, code: KeyCode, shift: bool) -> HandleResult {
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
