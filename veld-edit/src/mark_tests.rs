//! Tests for Marks that shift on edit.

use crate::editor::Editor;
use crate::editor_ops::EditorOps;
use crate::mark::Gravity;
use crate::motion::Motion;

#[test]
fn mark_shifts_on_insert() {
    let mut ed = Editor::new().with_text("hello");
    let id = ed.add_mark(0, 3, Gravity::Right);
    // Insert "xx" at col 1 → mark should shift from 3 to 5
    ed.move_cursor(&Motion::Column(1));
    ed.insert_text("xx");
    assert_eq!(ed.mark_position(id), Some((0, 5)));
}

#[test]
fn mark_shifts_on_delete() {
    let mut ed = Editor::new().with_text("hello");
    let id = ed.add_mark(0, 4, Gravity::Right);
    // Delete 2 chars at start → mark shifts from 4 to 2
    ed.delete(&Motion::Right);
    ed.delete(&Motion::Right);
    assert_eq!(ed.mark_position(id), Some((0, 2)));
}

#[test]
fn mark_gravity_left() {
    let mut ed = Editor::new().with_text("hello");
    let id = ed.add_mark(0, 2, Gravity::Left);
    // Insert at col 2 → Left gravity stays at 2
    ed.move_cursor(&Motion::Column(2));
    ed.insert_char('X');
    assert_eq!(ed.mark_position(id), Some((0, 2)));
}

#[test]
fn mark_gravity_right() {
    let mut ed = Editor::new().with_text("hello");
    let id = ed.add_mark(0, 2, Gravity::Right);
    // Insert at col 2 → Right gravity moves to 3
    ed.move_cursor(&Motion::Column(2));
    ed.insert_char('X');
    assert_eq!(ed.mark_position(id), Some((0, 3)));
}
