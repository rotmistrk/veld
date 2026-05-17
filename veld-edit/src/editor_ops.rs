//! EditorOps — the shared editor command vocabulary.
//! Keymaps translate keys into calls on this trait.

use crate::motion::{Direction, Motion};

/// Scope for replace operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplaceScope {
    Next,
    All,
    Selection,
}

/// The operations a keymap can perform on the editor.
pub trait EditorOps {
    fn move_cursor(&mut self, motion: &Motion);
    fn insert_char(&mut self, ch: char);
    fn insert_text(&mut self, text: &str);
    fn newline(&mut self);
    fn delete(&mut self, motion: &Motion);
    fn delete_selection(&mut self);
    fn select(&mut self, motion: &Motion);
    fn select_line(&mut self);
    fn select_all(&mut self);
    fn clear_selection(&mut self);
    fn undo(&mut self);
    fn redo(&mut self);
    fn copy(&mut self) -> String;
    fn cut(&mut self) -> String;
    fn paste(&mut self, text: &str);
    fn search(&mut self, pattern: &str, direction: Direction);
    fn search_next(&mut self);
    fn replace(&mut self, from: &str, to: &str, scope: ReplaceScope);
    fn indent(&mut self);
    fn dedent(&mut self);
    fn toggle_comment(&mut self);
    fn save(&mut self) -> Result<(), String>;
    fn line_count(&self) -> usize;
    fn cursor_line(&self) -> usize;
    fn cursor_col(&self) -> usize;
    fn is_modified(&self) -> bool;
    fn is_read_only(&self) -> bool;
}
