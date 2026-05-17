//! Integration tests for StatusBarChrome and CommandPalette.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::{assert_row, snapshot_full};
use veld_widgets::{CommandPalette, StatusBarChrome};

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

#[test]
fn command_palette_activates_on_colon() {
    let mut palette = CommandPalette::new(":");
    assert!(!palette.is_active());
    let result = palette.handle_event(&key(KeyCode::Char(':')));
    assert_eq!(result, veld_core::event::HandleResult::Consumed);
    assert!(palette.is_active());
}

#[test]
fn command_palette_typing() {
    let mut palette = CommandPalette::new(":");
    palette.activate();
    for ch in "hello".chars() {
        let _ = palette.handle_event(&key(KeyCode::Char(ch)));
    }
    assert_eq!(palette.input().text(), "hello");
}

#[test]
fn command_palette_escape_deactivates() {
    let mut palette = CommandPalette::new(":");
    palette.activate();
    for ch in "test".chars() {
        let _ = palette.handle_event(&key(KeyCode::Char(ch)));
    }
    let result = palette.handle_event(&key(KeyCode::Esc));
    assert_eq!(result, veld_core::event::HandleResult::Consumed);
    assert!(!palette.is_active());
}

#[test]
fn command_palette_enter_returns_text() {
    let mut palette = CommandPalette::new(":");
    palette.activate();
    for ch in "quit".chars() {
        let _ = palette.handle_event(&key(KeyCode::Char(ch)));
    }
    let result = palette.handle_event(&key(KeyCode::Enter));
    assert_eq!(result, veld_core::event::HandleResult::Consumed);
    let text = palette.take_input();
    assert_eq!(text, "quit");
    assert!(!palette.is_active());
}

#[test]
fn command_palette_renders_prompt_and_text() {
    let mut palette = CommandPalette::new(":");
    palette.activate();
    for ch in "cmd".chars() {
        let _ = palette.handle_event(&key(KeyCode::Char(ch)));
    }
    let mut leaf = Leaf::new(palette, theme());
    leaf.resize(Size::new(20, 1));
    leaf.select();
    leaf.render();
    assert_row(leaf.contents(), 0, ":cmd");
}

#[test]
fn command_palette_inactive_draws_nothing() {
    let palette = CommandPalette::new(":");
    let mut leaf = Leaf::new(palette, theme());
    leaf.resize(Size::new(20, 1));
    leaf.render();
    let lines = snapshot_full(leaf.contents());
    assert_eq!(lines[0].trim(), "");
}

#[test]
fn status_bar_chrome_has_no_border() {
    use veld_core::group::GroupCore;
    use veld_core::layout::StackLayout;
    use veld_core::style::{GlyphId, StyleId};

    let chrome = StatusBarChrome::new(StyleId::DEFAULT);
    let layout = StackLayout::new(
        veld_core::layout::Orientation::Horizontal,
        0,
        GlyphId::BORDER_WINDOW,
        StyleId::DEFAULT,
    );
    let mut group = GroupCore::new(chrome, Box::new(layout), theme());
    group.resize(Size::new(40, 1));
    group.render();
    // No border chars — just spaces
    let lines = snapshot_full(group.contents());
    assert_eq!(lines[0], " ".repeat(40));
}
