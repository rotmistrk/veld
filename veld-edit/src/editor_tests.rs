//! Integration tests for Editor + EditorOps.

use crate::cursor::Cursor;
use crate::document::{DocError, Document};
use crate::editor::Editor;
use crate::editor_ops::EditorOps;
use crate::motion::{Direction, Motion};
use crate::selection::Selection;
use std::sync::{Arc, Mutex};

#[test]
fn insert_char_updates_buffer() {
    let mut ed = Editor::new();
    ed.insert_char('a');
    assert_eq!(ed.buffer().line(0), Some("a"));
}

#[test]
fn newline_splits_line() {
    let mut ed = Editor::new().with_text("hello");
    ed.move_cursor(&Motion::Column(3));
    ed.newline();
    assert_eq!(ed.line_count(), 2);
    assert_eq!(ed.buffer().line(0), Some("hel"));
    assert_eq!(ed.buffer().line(1), Some("lo"));
}

#[test]
fn move_cursor_right() {
    let mut ed = Editor::new().with_text("abc");
    ed.move_cursor(&Motion::Right);
    assert_eq!(ed.cursor_col(), 1);
}

#[test]
fn move_cursor_down() {
    let mut ed = Editor::new().with_text("abc\ndef");
    ed.move_cursor(&Motion::Down);
    assert_eq!(ed.cursor_line(), 1);
    assert_eq!(ed.cursor_col(), 0);
}

#[test]
fn delete_char_forward() {
    let mut ed = Editor::new().with_text("abc");
    ed.delete(&Motion::Right);
    assert_eq!(ed.buffer().line(0), Some("bc"));
}

#[test]
fn undo_reverses_insert() {
    let mut ed = Editor::new();
    ed.insert_char('x');
    ed.undo();
    assert_eq!(ed.buffer().line(0), Some(""));
}

#[test]
fn redo_reapplies() {
    let mut ed = Editor::new();
    ed.insert_char('x');
    ed.undo();
    ed.redo();
    assert_eq!(ed.buffer().line(0), Some("x"));
}

#[test]
fn select_and_delete() {
    let mut ed = Editor::new().with_text("hello world");
    ed.select(&Motion::Repeat(Box::new(Motion::Right), 5));
    ed.delete_selection();
    assert_eq!(ed.buffer().line(0), Some(" world"));
}

#[test]
fn copy_returns_selected_text() {
    let mut ed = Editor::new().with_text("hello");
    ed.set_selection(Some(Selection::new(Cursor::new(0, 0), Cursor::new(0, 3))));
    let text = ed.copy();
    assert_eq!(text, "hel");
}

struct MockDoc {
    saved: Arc<Mutex<Option<String>>>,
    read_only: bool,
}

impl Document for MockDoc {
    fn load(&mut self) -> Result<String, DocError> {
        Ok(String::new())
    }
    fn save(&mut self, content: &str) -> Result<(), DocError> {
        *self.saved.lock().unwrap() = Some(content.to_string());
        Ok(())
    }
    fn is_read_only(&self) -> bool {
        self.read_only
    }
    fn path_hint(&self) -> Option<&str> {
        Some("test.txt")
    }
}

#[test]
fn save_calls_document() {
    let saved = Arc::new(Mutex::new(None));
    let doc = MockDoc {
        saved: saved.clone(),
        read_only: false,
    };
    let mut ed = Editor::new().with_text("content").with_document(Box::new(doc));
    let result = ed.save();
    assert!(result.is_ok());
    assert_eq!(*saved.lock().unwrap(), Some("content".to_string()));
}

#[test]
fn read_only_blocks_insert() {
    let saved = Arc::new(Mutex::new(None));
    let doc = MockDoc {
        saved: saved.clone(),
        read_only: true,
    };
    let mut ed = Editor::new().with_document(Box::new(doc));
    ed.insert_char('x');
    assert_eq!(ed.buffer().line(0), Some(""));
}

#[test]
fn word_forward_motion() {
    let mut ed = Editor::new().with_text("hello world foo");
    ed.move_cursor(&Motion::WordForward);
    assert_eq!(ed.cursor_col(), 6); // 'w' in "world"
}

#[test]
fn word_at_cursor_basic() {
    let mut ed = Editor::new().with_text("hello world");
    ed.move_cursor(&Motion::Column(2));
    assert_eq!(ed.word_at_cursor(), Some("hello".to_string()));
}

#[test]
fn apply_edit_replaces_range() {
    use crate::decoration::TextRange;
    let mut ed = Editor::new().with_text("hello world");
    let range = TextRange::new(0, 0, 0, 5);
    ed.apply_edit(&range, "goodbye");
    assert_eq!(ed.buffer().line(0), Some("goodbye world"));
}

#[test]
fn change_event_emitted() {
    use crate::change_event::{ChangeEvent, ChangeListener};
    use std::sync::{Arc, Mutex};

    struct Recorder {
        events: Arc<Mutex<Vec<ChangeEvent>>>,
    }
    impl ChangeListener for Recorder {
        fn on_change(&mut self, event: &ChangeEvent) {
            self.events.lock().unwrap().push(event.clone());
        }
    }

    let events = Arc::new(Mutex::new(Vec::new()));
    let mut ed = Editor::new();
    ed.add_listener(Box::new(Recorder { events: events.clone() }));
    ed.insert_char('a');
    let evts = events.lock().unwrap();
    assert_eq!(evts.len(), 1);
    assert_eq!(evts[0].new_text(), "a");
    assert_eq!(evts[0].version(), 1);
}
