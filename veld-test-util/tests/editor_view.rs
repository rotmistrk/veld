//! Integration tests for EditorView widget.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_edit::command::{Command, CommandRegistry};
use veld_edit::editor::Editor;
use veld_edit::keymaps::vim::VimKeymap;
use veld_test_util::snapshot;
use veld_widgets::EditorView;

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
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

fn make_view(text: &str) -> EditorView {
    let editor = Editor::new().with_text(text);
    EditorView::new(editor, Box::new(VimKeymap::new()), Box::new(EmptyRegistry))
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn char_key(ch: char) -> Event {
    Event::Key(KeyEvent::new(KeyCode::Char(ch), KeyMod::default()))
}

#[test]
fn editor_view_renders_text() {
    let view = make_view("hello\nworld");
    let mut leaf = Leaf::new(view, theme());
    leaf.resize(Size::new(20, 5));
    leaf.render();
    let lines = snapshot(leaf.contents(), 0, 0, 20, 2);
    assert!(lines[0].contains("hello"), "row 0: {:?}", lines[0]);
    assert!(lines[1].contains("world"), "row 1: {:?}", lines[1]);
}

#[test]
fn editor_view_shows_line_numbers() {
    let editor = Editor::new().with_text("aaa\nbbb\nccc");
    let view = EditorView::new(editor, Box::new(VimKeymap::new()), Box::new(EmptyRegistry)).with_line_numbers(true);
    let mut leaf = Leaf::new(view, theme());
    leaf.resize(Size::new(20, 5));
    leaf.render();
    let lines = snapshot(leaf.contents(), 0, 0, 20, 3);
    // Line numbers should appear: "1 │ aaa"
    assert!(lines[0].contains('1'), "row 0: {:?}", lines[0]);
    assert!(lines[0].contains('│'), "row 0 separator: {:?}", lines[0]);
    assert!(lines[0].contains("aaa"), "row 0 text: {:?}", lines[0]);
    assert!(lines[1].contains('2'), "row 1: {:?}", lines[1]);
}

#[test]
fn editor_view_cursor_visible() {
    let view = make_view("abc");
    let mut leaf = Leaf::new(view, theme());
    leaf.resize(Size::new(20, 3));
    leaf.select(); // focus
    leaf.render();
    // Cursor should be at position 0 (on 'a') — we can't easily check style
    // but we verify the char is rendered
    let lines = snapshot(leaf.contents(), 0, 0, 20, 1);
    assert!(lines[0].starts_with('a'), "cursor char: {:?}", lines[0]);
}

#[test]
fn editor_view_handles_typing() {
    let mut view = make_view("hello");
    // In vim normal mode, 'i' enters insert, then type chars
    let _ = view.handle_event(&char_key('i'));
    let _ = view.handle_event(&char_key('X'));
    assert_eq!(view.editor().line(0), Some("Xhello"), "text after insert");
}

#[test]
fn editor_view_vim_mode_switch() {
    let mut view = make_view("test");
    assert_eq!(view.mode_name(), "NORMAL");
    let _ = view.handle_event(&char_key('i'));
    assert_eq!(view.mode_name(), "INSERT");
    let _ = view.handle_event(&key(KeyCode::Esc));
    assert_eq!(view.mode_name(), "NORMAL");
}

#[test]
fn editor_view_command_line() {
    let mut view = make_view("text");
    // ':' opens command line in vim
    let _ = view.handle_event(&char_key(':'));
    // Type a command
    let _ = view.handle_event(&char_key('q'));
    // Enter executes (will fail since EmptyRegistry, but should close)
    let _ = view.handle_event(&key(KeyCode::Enter));
    // Command line should be closed now
    // Verify we're back to normal mode handling
    assert_eq!(view.mode_name(), "NORMAL");
}
