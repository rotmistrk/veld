//! Editor — the core state machine tying buffer, cursor, undo, document together.

use crate::buffer::TextBuffer;
use crate::cursor::Cursor;
use crate::document::Document;
use crate::motion::Motion;
use crate::motion_resolve;
use crate::selection::Selection;
use crate::undo::{EditOp, UndoLog};

use crate::motion::Direction;

/// The editor core. Owns buffer, cursor, undo, document.
pub struct Editor {
    buffer: TextBuffer,
    cursor: Cursor,
    selection: Option<Selection>,
    undo_log: UndoLog,
    document: Option<Box<dyn Document>>,
    modified: bool,
    last_search: Option<(String, Direction)>,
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
            last_search: None,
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
    pub fn line(&self, idx: usize) -> Option<&str> {
        self.buffer.line(idx)
    }

    pub(crate) fn resolve_motion(&self, motion: &Motion) -> Cursor {
        motion_resolve::resolve(&self.buffer, self.cursor, motion)
    }

    pub(crate) fn delete_selection_if_any(&mut self) {
        let sel = match self.selection.take() {
            Some(s) if !s.is_empty() => s,
            _ => return,
        };
        self.delete_range(sel.start(), sel.end());
        self.cursor = sel.start();
    }

    pub(crate) fn delete_range(&mut self, start: Cursor, end: Cursor) {
        let text = self.extract_range(start, end);
        if text.is_empty() {
            return;
        }
        self.remove_buffer_range(start, end);
        self.undo_log.record(EditOp::delete(start.line(), start.col(), &text));
        self.modified = true;
    }

    pub(crate) fn remove_buffer_range(&mut self, start: Cursor, end: Cursor) {
        if start.line() == end.line() {
            for _ in start.col()..end.col() {
                self.buffer.delete_char(start.line(), start.col());
            }
        } else {
            let mut count = self.buffer.line_len(start.line()) - start.col() + 1;
            for l in (start.line() + 1)..end.line() {
                count += self.buffer.line_len(l) + 1;
                let _ = l;
            }
            count += end.col();
            for _ in 0..count {
                self.buffer.delete_char(start.line(), start.col());
            }
        }
    }

    pub(crate) fn extract_range(&self, start: Cursor, end: Cursor) -> String {
        if start == end {
            return String::new();
        }
        if start.line() == end.line() {
            let line = self.buffer.line(start.line()).unwrap_or("");
            let chars: Vec<char> = line.chars().collect();
            return chars[start.col()..end.col()].iter().collect();
        }
        let mut result = String::new();
        let first = self.buffer.line(start.line()).unwrap_or("");
        let fchars: Vec<char> = first.chars().collect();
        result.extend(&fchars[start.col()..]);
        result.push('\n');
        for l in (start.line() + 1)..end.line() {
            result.push_str(self.buffer.line(l).unwrap_or(""));
            result.push('\n');
        }
        let last = self.buffer.line(end.line()).unwrap_or("");
        let lchars: Vec<char> = last.chars().collect();
        result.extend(&lchars[..end.col()]);
        result
    }

    pub(crate) fn insert_text_at(&mut self, line: usize, col: usize, text: &str) -> Cursor {
        let mut l = line;
        let mut c = col;
        for ch in text.chars() {
            if ch == '\n' {
                self.buffer.insert_newline(l, c);
                l += 1;
                c = 0;
            } else {
                self.buffer.insert_char(l, c, ch);
                c += 1;
            }
        }
        Cursor::new(l, c)
    }

    pub(crate) fn clamp_cursor(&mut self) {
        let lc = self.buffer.line_count();
        if self.cursor.line() >= lc {
            self.cursor.set_line(lc.saturating_sub(1));
        }
        let len = self.buffer.line_len(self.cursor.line());
        if self.cursor.col() > len {
            self.cursor.set_col(len);
        }
    }

    pub(crate) fn cursor_after_insert(line: usize, col: usize, text: &str) -> Cursor {
        let mut l = line;
        let mut c = col;
        for ch in text.chars() {
            if ch == '\n' {
                l += 1;
                c = 0;
            } else {
                c += 1;
            }
        }
        Cursor::new(l, c)
    }

    pub(crate) fn buf_mut(&mut self) -> &mut TextBuffer {
        &mut self.buffer
    }
    pub(crate) fn undo_log_mut(&mut self) -> &mut UndoLog {
        &mut self.undo_log
    }
    pub(crate) fn set_cursor(&mut self, c: Cursor) {
        self.cursor = c;
    }
    pub(crate) fn set_selection(&mut self, s: Option<Selection>) {
        self.selection = s;
    }
    pub(crate) fn set_modified(&mut self, m: bool) {
        self.modified = m;
    }
    pub(crate) fn modified_flag(&self) -> bool {
        self.modified
    }
    pub(crate) fn document_mut(&mut self) -> &mut Option<Box<dyn Document>> {
        &mut self.document
    }
    pub(crate) fn document_ref(&self) -> Option<&dyn Document> {
        self.document.as_deref()
    }
    pub(crate) fn last_search(&self) -> &Option<(String, Direction)> {
        &self.last_search
    }
    pub(crate) fn set_last_search(&mut self, s: Option<(String, Direction)>) {
        self.last_search = s;
    }
    pub(crate) fn set_buffer(&mut self, b: TextBuffer) {
        self.buffer = b;
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

impl PartialOrd for Cursor {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Cursor {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.line(), self.col()).cmp(&(other.line(), other.col()))
    }
}
