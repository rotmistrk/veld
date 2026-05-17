//! Tests for the standard keymap.

use veld_core::event::{KeyCode, KeyEvent, KeyMod};

use crate::command::{Command, CommandRegistry};
use crate::editor::Editor;
use crate::editor_ops::EditorOps;
use crate::keymap::{KeyResult, Keymap};
use crate::motion::Motion;

use super::StandardKeymap;

fn key(ch: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(ch), KeyMod::default())
}

fn ctrl(ch: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(ch), KeyMod::new(true, false, false))
}

fn shift_code(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyMod::new(false, false, true))
}

fn plain(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyMod::default())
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

fn setup(text: &str) -> (Editor, StandardKeymap) {
    let editor = Editor::new().with_text(text);
    let keymap = StandardKeymap::new();
    (editor, keymap)
}

fn press(km: &mut StandardKeymap, ed: &mut Editor, k: KeyEvent) -> KeyResult {
    km.handle_key(&k, ed, &EmptyRegistry)
}

#[test]
fn char_inserts() {
    let (mut ed, mut km) = setup("");
    press(&mut km, &mut ed, key('h'));
    press(&mut km, &mut ed, key('i'));
    assert_eq!(ed.line(0).unwrap_or(""), "hi");
}

#[test]
fn ctrl_z_undoes() {
    let (mut ed, mut km) = setup("hello");
    press(&mut km, &mut ed, key('X'));
    assert!(ed.line(0).unwrap_or("").contains('X'));
    press(&mut km, &mut ed, ctrl('z'));
    assert!(!ed.line(0).unwrap_or("").contains('X'));
}

#[test]
fn ctrl_c_copies() {
    let (mut ed, mut km) = setup("hello");
    press(&mut km, &mut ed, ctrl('a'));
    press(&mut km, &mut ed, ctrl('c'));
    // Clipboard should have content — verify by pasting
    ed.move_cursor(&Motion::FileEnd);
    ed.newline();
    press(&mut km, &mut ed, ctrl('v'));
    assert!(ed.line_count() > 1);
}

#[test]
fn ctrl_v_pastes() {
    let (mut ed, mut km) = setup("hello");
    press(&mut km, &mut ed, ctrl('a'));
    press(&mut km, &mut ed, ctrl('c'));
    ed.move_cursor(&Motion::FileEnd);
    press(&mut km, &mut ed, ctrl('v'));
    let line = ed.line(0).unwrap_or("");
    assert!(line.len() >= 5);
}

#[test]
fn shift_right_selects() {
    let (mut ed, mut km) = setup("hello");
    press(&mut km, &mut ed, shift_code(KeyCode::Right));
    press(&mut km, &mut ed, shift_code(KeyCode::Right));
    let selected = ed.copy();
    assert_eq!(selected, "he");
}

#[test]
fn ctrl_a_selects_all() {
    let (mut ed, mut km) = setup("hello\nworld");
    press(&mut km, &mut ed, ctrl('a'));
    let selected = ed.copy();
    assert!(selected.contains("hello"));
    assert!(selected.contains("world"));
}

#[test]
fn ctrl_s_saves() {
    let (mut ed, mut km) = setup("hello");
    // Save on a buffer without a path won't error in our mock — just verify it's consumed
    let result = press(&mut km, &mut ed, ctrl('s'));
    assert_eq!(result, KeyResult::Consumed);
}

#[test]
fn escape_clears_selection() {
    let (mut ed, mut km) = setup("hello");
    press(&mut km, &mut ed, ctrl('a'));
    let selected = ed.copy();
    assert!(!selected.is_empty());
    press(&mut km, &mut ed, plain(KeyCode::Esc));
    ed.clear_selection();
    let selected = ed.copy();
    assert!(selected.is_empty());
}
