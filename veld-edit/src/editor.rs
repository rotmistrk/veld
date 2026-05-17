//! Editor — the core state machine tying buffer, cursor, undo, document together.

use crate::buffer::TextBuffer;
use crate::change_event::{ChangeEvent, ChangeListener};
use crate::cursor::Cursor;
use crate::decoration::{Decoration, DecorationId, DecorationKind, TextRange};
use crate::document::Document;
use crate::mark::{Gravity, Mark, MarkId};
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
    decorations: Vec<Decoration>,
    next_decoration_id: u64,
    version: u64,
    listeners: Vec<Box<dyn ChangeListener>>,
    marks: Vec<Mark>,
    next_mark_id: u64,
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
            decorations: Vec::new(),
            next_decoration_id: 1,
            version: 0,
            listeners: Vec::new(),
            marks: Vec::new(),
            next_mark_id: 1,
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

    // --- Decorations ---

    pub fn add_decoration(&mut self, range: TextRange, kind: DecorationKind) -> DecorationId {
        let id = DecorationId(self.next_decoration_id);
        self.next_decoration_id += 1;
        self.decorations.push(Decoration::new(id, range, kind));
        id
    }

    pub fn add_decoration_full(&mut self, dec: Decoration) -> DecorationId {
        let id = DecorationId(self.next_decoration_id);
        self.next_decoration_id += 1;
        let dec = Decoration::new(id, *dec.range(), dec.kind().clone())
            .with_priority(dec.priority())
            .with_source(dec.source());
        self.decorations.push(dec);
        id
    }

    pub fn remove_decoration(&mut self, id: DecorationId) {
        self.decorations.retain(|d| d.id() != id);
    }

    pub fn decorations(&self) -> &[Decoration] {
        &self.decorations
    }

    pub fn decorations_for_line(&self, line: usize) -> Vec<&Decoration> {
        self.decorations
            .iter()
            .filter(|d| d.range().start_line() <= line && d.range().end_line() >= line)
            .collect()
    }

    pub fn clear_decorations_by_source(&mut self, source: &str) {
        self.decorations.retain(|d| d.source() != source);
    }

    // --- Change events ---

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn add_listener(&mut self, listener: Box<dyn ChangeListener>) {
        self.listeners.push(listener);
    }

    pub(crate) fn emit_change(&mut self, range: TextRange, new_text: &str) {
        self.version += 1;
        let event = ChangeEvent::new(range, new_text, self.version);
        for listener in &mut self.listeners {
            listener.on_change(&event);
        }
    }

    // --- Marks ---

    pub fn add_mark(&mut self, line: usize, col: usize, gravity: Gravity) -> MarkId {
        let id = MarkId(self.next_mark_id);
        self.next_mark_id += 1;
        self.marks.push(Mark::new(id, line, col, gravity));
        id
    }

    pub fn remove_mark(&mut self, id: MarkId) {
        self.marks.retain(|m| m.id() != id);
    }

    pub fn mark_position(&self, id: MarkId) -> Option<(usize, usize)> {
        self.marks.iter().find(|m| m.id() == id).map(|m| (m.line(), m.col()))
    }

    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }

    pub(crate) fn shift_marks_after_insert(&mut self, line: usize, col: usize, text: &str) {
        let newlines: Vec<usize> = text
            .char_indices()
            .filter(|(_, c)| *c == '\n')
            .map(|(i, _)| i)
            .collect();
        let nl_count = newlines.len();
        let last_line_len = if nl_count > 0 {
            text[newlines[nl_count - 1] + 1..].chars().count()
        } else {
            text.chars().count()
        };

        for mark in &mut self.marks {
            if mark.line() < line {
                continue;
            }
            if mark.line() == line {
                if mark.col() < col {
                    continue;
                }
                if mark.col() == col && mark.gravity() == Gravity::Left {
                    continue;
                }
                // Mark is after insert point on same line
                if nl_count > 0 {
                    let new_line = line + nl_count;
                    let new_col = mark.col() - col + last_line_len;
                    mark.set_position(new_line, new_col);
                } else {
                    mark.set_position(line, mark.col() + last_line_len);
                }
            } else {
                // mark.line() > line
                mark.set_position(mark.line() + nl_count, mark.col());
            }
        }
    }

    pub(crate) fn shift_marks_after_delete(
        &mut self,
        start_line: usize,
        start_col: usize,
        end_line: usize,
        end_col: usize,
    ) {
        for mark in &mut self.marks {
            if mark.line() < start_line || (mark.line() == start_line && mark.col() < start_col) {
                continue;
            }
            // Mark is inside deleted range
            if mark.line() < end_line || (mark.line() == end_line && mark.col() <= end_col) {
                mark.set_position(start_line, start_col);
                continue;
            }
            // Mark is after deleted range
            if mark.line() == end_line {
                let new_col = start_col + (mark.col() - end_col);
                mark.set_position(start_line, new_col);
            } else {
                let lines_removed = end_line - start_line;
                mark.set_position(mark.line() - lines_removed, mark.col());
            }
        }
    }

    // --- Word at cursor ---

    pub fn word_at_cursor(&self) -> Option<String> {
        self.word_at(self.cursor.line(), self.cursor.col())
    }

    pub fn word_at(&self, line: usize, col: usize) -> Option<String> {
        let text = self.buffer.line(line)?;
        let chars: Vec<char> = text.chars().collect();
        if col > chars.len() {
            return None;
        }
        if col == chars.len() || !is_word_char(chars[col]) {
            if col == 0 {
                return None;
            }
            if !is_word_char(chars[col.saturating_sub(1)]) {
                return None;
            }
        }
        let mut start = col;
        if start < chars.len() && is_word_char(chars[start]) {
            while start > 0 && is_word_char(chars[start - 1]) {
                start -= 1;
            }
        } else {
            start = col.saturating_sub(1);
            while start > 0 && is_word_char(chars[start - 1]) {
                start -= 1;
            }
        }
        let mut end = start;
        while end < chars.len() && is_word_char(chars[end]) {
            end += 1;
        }
        if start == end {
            return None;
        }
        Some(chars[start..end].iter().collect())
    }

    // --- Range edit API ---

    pub fn apply_edit(&mut self, range: &TextRange, new_text: &str) {
        let start = Cursor::new(range.start_line(), range.start_col());
        let end = Cursor::new(range.end_line(), range.end_col());
        // Delete the range
        if start != end {
            let text = self.extract_range(start, end);
            if !text.is_empty() {
                self.remove_buffer_range(start, end);
                self.undo_log.record(EditOp::delete(start.line(), start.col(), &text));
                self.shift_marks_after_delete(range.start_line(), range.start_col(), range.end_line(), range.end_col());
            }
        }
        // Insert new text
        if !new_text.is_empty() {
            let end_cursor = self.insert_text_at(start.line(), start.col(), new_text);
            self.undo_log
                .record(EditOp::insert(start.line(), start.col(), new_text));
            self.shift_marks_after_insert(start.line(), start.col(), new_text);
            self.set_cursor(end_cursor);
        } else {
            self.set_cursor(start);
        }
        self.modified = true;
        self.emit_change(*range, new_text);
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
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
