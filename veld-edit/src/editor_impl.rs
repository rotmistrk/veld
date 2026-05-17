// EditorOps implementation for Editor.

use crate::buffer::TextBuffer;
use crate::cursor::Cursor;
use crate::decoration::TextRange;
use crate::editor::Editor;
use crate::editor_ops::{EditorOps, ReplaceScope};
use crate::motion::{Direction, Motion};
use crate::selection::Selection;
use crate::undo::EditOp;

impl EditorOps for Editor {
    fn move_cursor(&mut self, motion: &Motion) {
        self.undo_log_mut().seal();
        let target = self.resolve_motion(motion);
        self.set_cursor(target);
        self.set_selection(None);
    }

    fn insert_char(&mut self, ch: char) {
        if self.is_read_only() {
            return;
        }
        self.delete_selection_if_any();
        let (l, c) = (self.cursor().line(), self.cursor().col());
        self.buf_mut().insert_char(l, c, ch);
        self.undo_log_mut().record(EditOp::insert(l, c, &ch.to_string()));
        let text = ch.to_string();
        self.shift_marks_after_insert(l, c, &text);
        self.set_cursor(Cursor::new(l, c + 1));
        self.set_modified(true);
        let range = TextRange::new(l, c, l, c);
        self.emit_change(range, &text);
    }

    fn insert_text(&mut self, text: &str) {
        if self.is_read_only() {
            return;
        }
        self.delete_selection_if_any();
        let (l, c) = (self.cursor().line(), self.cursor().col());
        let end = self.insert_text_at(l, c, text);
        self.undo_log_mut().record(EditOp::insert(l, c, text));
        self.shift_marks_after_insert(l, c, text);
        self.set_cursor(end);
        self.set_modified(true);
        let range = TextRange::new(l, c, l, c);
        self.emit_change(range, text);
    }

    fn newline(&mut self) {
        if self.is_read_only() {
            return;
        }
        self.delete_selection_if_any();
        let (l, c) = (self.cursor().line(), self.cursor().col());
        self.buf_mut().insert_newline(l, c);
        self.undo_log_mut().record(EditOp::insert(l, c, "\n"));
        self.shift_marks_after_insert(l, c, "\n");
        self.set_cursor(Cursor::new(l + 1, 0));
        self.set_modified(true);
        let range = TextRange::new(l, c, l, c);
        self.emit_change(range, "\n");
    }

    fn delete(&mut self, motion: &Motion) {
        if self.is_read_only() {
            return;
        }
        let target = self.resolve_motion(motion);
        let cur = self.cursor();
        let (s, e) = if cur <= target {
            (cur, target)
        } else {
            (target, cur)
        };
        self.shift_marks_after_delete(s.line(), s.col(), e.line(), e.col());
        let range = TextRange::new(s.line(), s.col(), e.line(), e.col());
        self.delete_range(s, e);
        self.set_cursor(s);
        self.emit_change(range, "");
    }

    fn delete_selection(&mut self) {
        if self.is_read_only() {
            return;
        }
        if let Some(sel) = self.selection() {
            if !sel.is_empty() {
                let s = sel.start();
                let e = sel.end();
                self.shift_marks_after_delete(s.line(), s.col(), e.line(), e.col());
                let range = TextRange::new(s.line(), s.col(), e.line(), e.col());
                self.delete_selection_if_any();
                self.emit_change(range, "");
                return;
            }
        }
        self.delete_selection_if_any();
    }

    fn select(&mut self, motion: &Motion) {
        let target = self.resolve_motion(motion);
        let sel = if let Some(s) = self.selection() {
            Selection::new(s.anchor(), target)
        } else {
            Selection::new(self.cursor(), target)
        };
        self.set_selection(Some(sel));
        self.set_cursor(target);
    }

    fn select_line(&mut self) {
        let l = self.cursor().line();
        let ec = self.buffer().line_len(l);
        self.set_selection(Some(Selection::new(Cursor::new(l, 0), Cursor::new(l, ec))));
    }

    fn select_all(&mut self) {
        let last = self.buffer().line_count().saturating_sub(1);
        let lc = self.buffer().line_len(last);
        self.set_selection(Some(Selection::new(Cursor::new(0, 0), Cursor::new(last, lc))));
        self.set_cursor(Cursor::new(last, lc));
    }

    fn clear_selection(&mut self) {
        self.set_selection(None);
    }

    fn undo(&mut self) {
        if let Some(ops) = self.undo_log_mut().undo() {
            for op in ops.iter().rev() {
                match op {
                    EditOp::Insert { line, col, text } => {
                        let end = Editor::cursor_after_insert(*line, *col, text);
                        self.remove_buffer_range(Cursor::new(*line, *col), end);
                        self.set_cursor(Cursor::new(*line, *col));
                    }
                    EditOp::Delete { line, col, text } => {
                        let end = self.insert_text_at(*line, *col, text);
                        self.set_cursor(end);
                    }
                }
            }
            self.clamp_cursor();
            self.set_modified(true);
        }
    }

    fn redo(&mut self) {
        if let Some(ops) = self.undo_log_mut().redo() {
            for op in ops.iter() {
                match op {
                    EditOp::Insert { line, col, text } => {
                        let end = self.insert_text_at(*line, *col, text);
                        self.set_cursor(end);
                    }
                    EditOp::Delete { line, col, text } => {
                        let end = Editor::cursor_after_insert(*line, *col, text);
                        self.remove_buffer_range(Cursor::new(*line, *col), end);
                        self.set_cursor(Cursor::new(*line, *col));
                    }
                }
            }
            self.clamp_cursor();
            self.set_modified(true);
        }
    }

    fn copy(&mut self) -> String {
        match self.selection() {
            Some(sel) if !sel.is_empty() => self.extract_range(sel.start(), sel.end()),
            _ => String::new(),
        }
    }

    fn cut(&mut self) -> String {
        let t = self.copy();
        if !t.is_empty() {
            self.delete_selection();
        }
        t
    }

    fn paste(&mut self, text: &str) {
        if self.is_read_only() {
            return;
        }
        self.delete_selection_if_any();
        self.insert_text(text);
    }

    fn search(&mut self, pattern: &str, direction: Direction) {
        self.set_last_search(Some((pattern.to_string(), direction)));
        self.search_next();
    }

    fn search_next(&mut self) {
        let (pat, dir) = match self.last_search().clone() {
            Some(s) => s,
            None => return,
        };
        let lc = self.line_count();
        let (sl, sc) = (self.cursor().line(), self.cursor().col());
        for offset in 0..lc {
            let l = match dir {
                Direction::Forward => (sl + offset) % lc,
                Direction::Backward => (sl + lc - offset) % lc,
            };
            let text = self.buffer().line(l).unwrap_or("").to_string();
            let found = match dir {
                Direction::Forward => {
                    let from = if l == sl {
                        sc + 1
                    } else {
                        0
                    };
                    text.get(from..).and_then(|s| s.find(&pat)).map(|p| from + p)
                }
                Direction::Backward => {
                    let upto = if l == sl {
                        sc
                    } else {
                        text.len()
                    };
                    text.get(..upto).and_then(|s| s.rfind(&pat))
                }
            };
            if let Some(bp) = found {
                self.set_cursor(Cursor::new(l, text[..bp].chars().count()));
                return;
            }
        }
    }

    fn replace(&mut self, from: &str, to: &str, scope: ReplaceScope) {
        if self.is_read_only() {
            return;
        }
        match scope {
            ReplaceScope::Next => {
                self.search(from, Direction::Forward);
                let s = self.cursor();
                let e = Cursor::new(s.line(), s.col() + from.chars().count());
                self.delete_range(s, e);
                self.set_cursor(s);
                self.insert_text(to);
            }
            ReplaceScope::All => {
                let content = self.buffer().contents().replace(from, to);
                self.set_buffer(TextBuffer::from_text(&content));
                self.clamp_cursor();
                self.set_modified(true);
            }
            ReplaceScope::Selection => {}
        }
    }

    fn indent(&mut self) {
        if self.is_read_only() {
            return;
        }
        let l = self.cursor().line();
        for _ in 0..4 {
            self.buf_mut().insert_char(l, 0, ' ');
        }
        self.undo_log_mut().record(EditOp::insert(l, 0, "    "));
        self.set_cursor(Cursor::new(l, self.cursor().col() + 4));
        self.set_modified(true);
    }

    fn dedent(&mut self) {
        if self.is_read_only() {
            return;
        }
        let l = self.cursor().line();
        let text = self.buffer().line(l).unwrap_or("").to_string();
        let sp = text.chars().take(4).take_while(|c| *c == ' ').count();
        if sp == 0 {
            return;
        }
        for _ in 0..sp {
            self.buf_mut().delete_char(l, 0);
        }
        self.undo_log_mut().record(EditOp::delete(l, 0, &" ".repeat(sp)));
        self.set_cursor(Cursor::new(l, self.cursor().col().saturating_sub(sp)));
        self.set_modified(true);
    }

    fn toggle_comment(&mut self) {}

    fn save(&mut self) -> Result<(), String> {
        let content = self.buffer().contents();
        match self.document_mut() {
            Some(doc) => {
                doc.save(&content).map_err(|e| e.message().to_string())?;
                self.set_modified(false);
                Ok(())
            }
            None => Err("no document attached".to_string()),
        }
    }

    fn line_count(&self) -> usize {
        self.buffer().line_count()
    }
    fn cursor_line(&self) -> usize {
        self.cursor().line()
    }
    fn cursor_col(&self) -> usize {
        self.cursor().col()
    }
    fn is_modified(&self) -> bool {
        self.modified_flag()
    }
    fn is_read_only(&self) -> bool {
        self.document_ref().is_some_and(|d| d.is_read_only())
    }
}
