//! Tests for the vim keymap.

use veld_core::event::{KeyCode, KeyEvent, KeyMod};

use crate::command::{CmdResult, Command, CommandRegistry};
use crate::editor::Editor;
use crate::editor_ops::EditorOps;
use crate::keymap::{KeyResult, Keymap};

use super::{VimKeymap, VimMode};

fn key(ch: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(ch), KeyMod::default())
}

fn ctrl(ch: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(ch), KeyMod::new(true, false, false))
}

fn esc() -> KeyEvent {
    KeyEvent::new(KeyCode::Esc, KeyMod::default())
}

struct EmptyRegistry;

impl CommandRegistry for EmptyRegistry {
    fn find(&self, _name: &str) -> Option<&dyn Command> {
        None
    }
    fn names(&self) -> Vec<&str> {
        vec![]
    }
}

fn setup(text: &str) -> (Editor, VimKeymap) {
    let editor = Editor::new().with_text(text);
    let keymap = VimKeymap::new();
    (editor, keymap)
}

fn press(keymap: &mut VimKeymap, editor: &mut Editor, k: KeyEvent) -> KeyResult {
    keymap.handle_key(&k, editor, &EmptyRegistry)
}

#[test]
fn normal_h_moves_left() {
    let (mut ed, mut km) = setup("hello");
    ed.move_cursor(&crate::motion::Motion::Right);
    ed.move_cursor(&crate::motion::Motion::Right);
    assert_eq!(ed.cursor_col(), 2);
    press(&mut km, &mut ed, key('h'));
    assert_eq!(ed.cursor_col(), 1);
}

#[test]
fn normal_j_moves_down() {
    let (mut ed, mut km) = setup("line1\nline2\nline3");
    assert_eq!(ed.cursor_line(), 0);
    press(&mut km, &mut ed, key('j'));
    assert_eq!(ed.cursor_line(), 1);
}

#[test]
fn normal_w_word_forward() {
    let (mut ed, mut km) = setup("hello world");
    assert_eq!(ed.cursor_col(), 0);
    press(&mut km, &mut ed, key('w'));
    // Should move to start of "world"
    assert!(ed.cursor_col() > 0);
}

#[test]
fn normal_dd_deletes_line() {
    let (mut ed, mut km) = setup("line1\nline2\nline3");
    assert_eq!(ed.line_count(), 3);
    press(&mut km, &mut ed, key('d'));
    press(&mut km, &mut ed, key('d'));
    // Line count should decrease
    assert!(ed.line_count() < 3);
}

#[test]
fn normal_dw_deletes_word() {
    let (mut ed, mut km) = setup("hello world");
    press(&mut km, &mut ed, key('d'));
    press(&mut km, &mut ed, key('w'));
    let line = ed.line(0).unwrap_or("");
    // "hello " should be deleted, leaving "world"
    assert!(!line.starts_with("hello"));
}

#[test]
fn normal_i_enters_insert() {
    let (mut ed, mut km) = setup("hello");
    press(&mut km, &mut ed, key('i'));
    assert_eq!(km.mode(), VimMode::Insert);
}

#[test]
fn insert_char_inserts() {
    let (mut ed, mut km) = setup("");
    press(&mut km, &mut ed, key('i'));
    press(&mut km, &mut ed, key('a'));
    press(&mut km, &mut ed, key('b'));
    let line = ed.line(0).unwrap_or("");
    assert_eq!(line, "ab");
}

#[test]
fn insert_escape_returns_normal() {
    let (mut ed, mut km) = setup("hello");
    press(&mut km, &mut ed, key('i'));
    assert_eq!(km.mode(), VimMode::Insert);
    press(&mut km, &mut ed, esc());
    assert_eq!(km.mode(), VimMode::Normal);
}

#[test]
fn normal_v_enters_visual() {
    let (mut ed, mut km) = setup("hello");
    press(&mut km, &mut ed, key('v'));
    assert_eq!(km.mode(), VimMode::Visual);
}

#[test]
fn visual_d_deletes_selection() {
    let (mut ed, mut km) = setup("hello world");
    press(&mut km, &mut ed, key('v'));
    press(&mut km, &mut ed, key('l'));
    press(&mut km, &mut ed, key('l'));
    press(&mut km, &mut ed, key('d'));
    let line = ed.line(0).unwrap_or("");
    // First chars should be deleted
    assert!(!line.starts_with("hel"));
    assert_eq!(km.mode(), VimMode::Normal);
}

#[test]
fn count_3j_moves_3_down() {
    let (mut ed, mut km) = setup("a\nb\nc\nd\ne");
    assert_eq!(ed.cursor_line(), 0);
    press(&mut km, &mut ed, key('3'));
    press(&mut km, &mut ed, key('j'));
    assert_eq!(ed.cursor_line(), 3);
}

#[test]
fn colon_opens_command_line() {
    let (mut ed, mut km) = setup("hello");
    let result = press(&mut km, &mut ed, key(':'));
    assert!(matches!(result, KeyResult::OpenCommandLine(_)));
}

#[test]
fn normal_u_undoes() {
    let (mut ed, mut km) = setup("hello");
    // Enter insert, type, escape, then undo
    press(&mut km, &mut ed, key('i'));
    press(&mut km, &mut ed, key('X'));
    press(&mut km, &mut ed, esc());
    let line_before = ed.line(0).unwrap_or("").to_string();
    assert!(line_before.contains('X'));
    press(&mut km, &mut ed, key('u'));
    let line_after = ed.line(0).unwrap_or("").to_string();
    assert!(!line_after.contains('X'));
}

#[test]
fn normal_p_pastes() {
    let (mut ed, mut km) = setup("hello world");
    // yank word, then paste
    press(&mut km, &mut ed, key('y'));
    press(&mut km, &mut ed, key('w'));
    // Move to end
    press(&mut km, &mut ed, key('$'));
    press(&mut km, &mut ed, key('p'));
    let line = ed.line(0).unwrap_or("");
    // Line should be longer than original
    assert!(line.len() > "hello world".len());
}
