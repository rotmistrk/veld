//! EditorApi — programmatic access for MCP and automation.

use super::decoration::{Decoration, DecorationId, TextRange};

/// Programmatic API for editor manipulation.
pub trait EditorApi {
    /// Get text within the given range.
    fn get_text(&self, range: &TextRange) -> String;

    /// Replace text in the given range.
    fn set_text(&mut self, range: &TextRange, text: &str);

    /// Get the current cursor position as (line, col).
    fn get_cursor(&self) -> (usize, usize);

    /// Set the cursor position.
    fn set_cursor(&mut self, line: usize, col: usize);

    /// Get the current selection, if any.
    fn get_selection(&self) -> Option<TextRange>;

    /// Set the selection.
    fn set_selection(&mut self, range: TextRange);

    /// Get the currently visible range.
    fn get_visible_range(&self) -> TextRange;

    /// Get the document version counter.
    fn get_document_version(&self) -> u64;

    /// Get the word at the given position.
    fn get_word_at(&self, line: usize, col: usize) -> Option<String>;

    /// Add a decoration and return its id.
    fn add_decoration(&mut self, dec: Decoration) -> DecorationId;

    /// Remove a decoration by id.
    fn remove_decoration(&mut self, id: DecorationId);

    /// Set a breakpoint on the given line.
    fn set_breakpoint(&mut self, line: usize);

    /// Clear a breakpoint on the given line.
    fn clear_breakpoint(&mut self, line: usize);

    /// Fold the region between start and end lines.
    fn fold(&mut self, start: usize, end: usize);

    /// Unfold the region at the given line.
    fn unfold(&mut self, line: usize);
}
