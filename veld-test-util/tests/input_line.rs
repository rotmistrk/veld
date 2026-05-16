//! Integration tests for InputLine widget.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::assert_row;
use veld_widgets::InputLine;

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn ctrl_key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::new(true, false, false)))
}

#[test]
fn input_line_insert_chars() {
    let mut input = InputLine::new();
    for ch in "hello".chars() {
        let _ = input.handle_event(&key(KeyCode::Char(ch)));
    }
    assert_eq!(input.text(), "hello");
    assert_eq!(input.cursor(), 5);
}

#[test]
fn input_line_backspace() {
    let mut input = InputLine::new();
    for ch in "abc".chars() {
        let _ = input.handle_event(&key(KeyCode::Char(ch)));
    }
    let _ = input.handle_event(&key(KeyCode::Backspace));
    assert_eq!(input.text(), "ab");
    assert_eq!(input.cursor(), 2);
}

#[test]
fn input_line_cursor_movement() {
    let mut input = InputLine::with_text("hello");
    assert_eq!(input.cursor(), 5);

    let _ = input.handle_event(&key(KeyCode::Home));
    assert_eq!(input.cursor(), 0);

    let _ = input.handle_event(&key(KeyCode::End));
    assert_eq!(input.cursor(), 5);

    let _ = input.handle_event(&key(KeyCode::Left));
    assert_eq!(input.cursor(), 4);

    let _ = input.handle_event(&key(KeyCode::Right));
    assert_eq!(input.cursor(), 5);
}

#[test]
fn input_line_word_nav() {
    let mut input = InputLine::with_text("hello world");
    assert_eq!(input.cursor(), 11);

    let _ = input.handle_event(&ctrl_key(KeyCode::Left));
    assert_eq!(input.cursor(), 6);

    let _ = input.handle_event(&ctrl_key(KeyCode::Left));
    assert_eq!(input.cursor(), 0);

    let _ = input.handle_event(&ctrl_key(KeyCode::Right));
    assert_eq!(input.cursor(), 6);
}

#[test]
fn input_line_delete_to_end() {
    let mut input = InputLine::with_text("hello");
    let _ = input.handle_event(&key(KeyCode::Home));
    let _ = input.handle_event(&ctrl_key(KeyCode::Char('k')));
    assert_eq!(input.text(), "");
    assert_eq!(input.cursor(), 0);
}

#[test]
fn input_line_delete_word() {
    let mut input = InputLine::with_text("hello world");
    let _ = input.handle_event(&ctrl_key(KeyCode::Char('w')));
    assert_eq!(input.text(), "hello ");
    assert_eq!(input.cursor(), 6);
}

#[test]
fn input_line_renders_text() {
    let mut leaf = Leaf::new(InputLine::with_text("Hello"), theme());
    leaf.resize(Size::new(20, 1));
    leaf.render();
    assert_row(leaf.contents(), 0, "Hello");
}

#[test]
fn input_line_password_mode() {
    let mut leaf = Leaf::new(InputLine::with_text("abc").with_echo_char('*'), theme());
    leaf.resize(Size::new(20, 1));
    leaf.render();
    assert_row(leaf.contents(), 0, "***");
}
