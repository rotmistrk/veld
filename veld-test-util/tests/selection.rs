//! Integration tests for InputLine selection (Selectable trait).

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::style::StyleId;
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_widgets::{InputLine, Selectable};

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}
fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}
fn shift_key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::new(false, false, true)))
}
fn ctrl_key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::new(true, false, false)))
}
fn ctrl_shift_key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::new(true, false, true)))
}

#[test]
fn shift_right_creates_selection() {
    let mut input = InputLine::with_text("hello");
    let _ = input.handle_event(&key(KeyCode::Home));
    for _ in 0..3 {
        let _ = input.handle_event(&shift_key(KeyCode::Right));
    }
    assert_eq!(input.selection(), Some((0, 3)));
    assert_eq!(input.selected_text(), "hel");
}

#[test]
fn shift_left_extends_selection() {
    let mut input = InputLine::with_text("hello");
    for _ in 0..2 {
        let _ = input.handle_event(&shift_key(KeyCode::Left));
    }
    assert_eq!(input.selection(), Some((3, 5)));
    assert_eq!(input.selected_text(), "lo");
}

#[test]
fn typing_replaces_selection() {
    let mut input = InputLine::with_text("hello");
    input.select_all();
    let _ = input.handle_event(&key(KeyCode::Char('x')));
    assert_eq!(input.text(), "x");
    assert_eq!(input.selection(), None);
}

#[test]
fn backspace_deletes_selection() {
    let mut input = InputLine::with_text("hello");
    input.select_range(1, 4);
    let _ = input.handle_event(&key(KeyCode::Backspace));
    assert_eq!(input.text(), "ho");
    assert_eq!(input.cursor(), 1);
}

#[test]
fn ctrl_c_copies() {
    let mut input = InputLine::with_text("hello");
    input.select_range(0, 3);
    let _ = input.handle_event(&ctrl_key(KeyCode::Char('c')));
    let _ = input.handle_event(&key(KeyCode::End));
    let _ = input.handle_event(&ctrl_key(KeyCode::Char('v')));
    assert_eq!(input.text(), "hellohel");
}

#[test]
fn ctrl_x_cuts() {
    let mut input = InputLine::with_text("hello");
    input.select_range(0, 3);
    let _ = input.handle_event(&ctrl_key(KeyCode::Char('x')));
    assert_eq!(input.text(), "lo");
    let _ = input.handle_event(&ctrl_key(KeyCode::Char('v')));
    assert_eq!(input.text(), "hello");
}

#[test]
fn nav_clears_selection() {
    let mut input = InputLine::with_text("hello");
    input.select_all();
    let _ = input.handle_event(&key(KeyCode::Right));
    assert_eq!(input.selection(), None);
}

#[test]
fn select_all_via_ctrl_a() {
    let mut input = InputLine::with_text("hello");
    let _ = input.handle_event(&ctrl_key(KeyCode::Char('a')));
    assert_eq!(input.selection(), Some((0, 5)));
}

#[test]
fn selection_renders_highlighted() {
    let mut leaf = Leaf::new(InputLine::with_text("hello"), theme());
    leaf.resize(Size::new(20, 1));
    leaf.content_mut().select_range(1, 4);
    leaf.render();
    let cells = leaf.contents().cells();
    // Before selection: default style
    assert_eq!(cells[0].style(), StyleId::DEFAULT);
    // Selected region: SELECTION style
    assert_eq!(cells[1].style(), StyleId::SELECTION);
    assert_eq!(cells[2].style(), StyleId::SELECTION);
    assert_eq!(cells[3].style(), StyleId::SELECTION);
    // After selection: default style
    assert_eq!(cells[4].style(), StyleId::DEFAULT);
}

#[test]
fn ctrl_shift_left_selects_word() {
    let mut input = InputLine::with_text("hello world");
    let _ = input.handle_event(&ctrl_shift_key(KeyCode::Left));
    assert_eq!(input.selection(), Some((6, 11)));
    assert_eq!(input.selected_text(), "world");
}
