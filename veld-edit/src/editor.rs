//! Editor — the core state machine tying buffer, cursor, undo, document together.
//!
//! Full implementation comes in the next iteration.

use crate::buffer::TextBuffer;
use crate::cursor::Cursor;
use crate::document::Document;
use crate::selection::Selection;
use crate::undo::UndoLog;

/// The editor core. Owns buffer, cursor, undo, document.
#[allow(dead_code)]
pub struct Editor {
    buffer: TextBuffer,
    cursor: Cursor,
    selection: Option<Selection>,
    undo_log: UndoLog,
    document: Option<Box<dyn Document>>,
    modified: bool,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            buffer: TextBuffer::new(),
            cursor: Cursor::default(),
            selection: None,
            undo_log: UndoLog::new(),
            document: None,
            modified: false,
        }
    }

    pub fn with_document(mut self, doc: Box<dyn Document>) -> Self {
        self.document = Some(doc);
        self
    }

    pub fn with_text(mut self, text: &str) -> Self {
        self.buffer = TextBuffer::from_text(text);
        self
    }

    pub fn buffer(&self) -> &TextBuffer {
        &self.buffer
    }

    pub fn cursor(&self) -> Cursor {
        self.cursor
    }

    pub fn selection(&self) -> Option<Selection> {
        self.selection
    }

    pub fn is_modified(&self) -> bool {
        self.modified
    }

    pub fn line_count(&self) -> usize {
        self.buffer.line_count()
    }

    pub fn line(&self, idx: usize) -> Option<&str> {
        self.buffer.line(idx)
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}
