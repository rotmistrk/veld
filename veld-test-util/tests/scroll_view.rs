//! Integration tests for ScrollView.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::{assert_row, snapshot_full};
use veld_widgets::{ScrollContent, ScrollView};

/// Test content: numbered lines.
struct NumberedLines {
    count: usize,
}

impl NumberedLines {
    fn new(count: usize) -> Self {
        Self { count }
    }
}

impl ScrollContent for NumberedLines {
    fn line_count(&self) -> usize {
        self.count
    }

    fn render_line(&self, index: usize) -> String {
        format!("Line {}", index + 1)
    }
}

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

#[test]
fn scroll_view_renders_visible_lines() {
    let content = NumberedLines::new(20);
    let sv = ScrollView::new(Box::new(content));
    let mut leaf = Leaf::new(sv, theme());
    leaf.resize(Size::new(20, 5));
    leaf.render();
    let lines = snapshot_full(leaf.contents());
    // Scrollbar on right edge; text in first 19 cols
    assert!(lines[0].starts_with("Line 1"));
    assert!(lines[4].starts_with("Line 5"));
}

#[test]
fn scroll_view_scrolls_down() {
    let content = NumberedLines::new(20);
    let mut sv = ScrollView::new(Box::new(content));
    sv.scroll_down(3, 5);
    let mut leaf = Leaf::new(sv, theme());
    leaf.resize(Size::new(20, 5));
    leaf.render();
    let lines = snapshot_full(leaf.contents());
    assert!(lines[0].starts_with("Line 4"));
    assert!(lines[4].starts_with("Line 8"));
}

#[test]
fn scroll_view_scrollbar_position() {
    let content = NumberedLines::new(20);
    let sv = ScrollView::new(Box::new(content));
    let mut leaf = Leaf::new(sv, theme());
    // Width 10: 9 for text + 1 for scrollbar
    leaf.resize(Size::new(10, 5));
    leaf.render();
    let lines = snapshot_full(leaf.contents());
    // Last column should have scrollbar chars
    let last_col: String = lines.iter().map(|l| l.chars().last().unwrap_or(' ')).collect();
    assert!(last_col.contains('█') || last_col.contains('░'));
}

#[test]
fn scroll_view_key_navigation() {
    let content = NumberedLines::new(20);
    let mut sv = ScrollView::new(Box::new(content));
    let result = sv.handle_event(&key(KeyCode::Down));
    assert_eq!(result, veld_core::event::HandleResult::Consumed);
    assert_eq!(sv.scroll_y(), 1);

    let _ = sv.handle_event(&key(KeyCode::Up));
    assert_eq!(sv.scroll_y(), 0);
}

#[test]
fn scroll_view_clamps_scroll() {
    let content = NumberedLines::new(5);
    let mut sv = ScrollView::new(Box::new(content));
    sv.scroll_down(100, 5);
    assert_eq!(sv.scroll_y(), 0); // 5 lines in 5 viewport = no scroll
}

#[test]
fn scroll_view_page_navigation() {
    let content = NumberedLines::new(50);
    let mut sv = ScrollView::new(Box::new(content));
    let _ = sv.handle_event(&key(KeyCode::PageDown));
    assert_eq!(sv.scroll_y(), 10);
    let _ = sv.handle_event(&key(KeyCode::PageUp));
    assert_eq!(sv.scroll_y(), 0);
}

#[test]
fn scroll_view_no_scrollbar_when_content_fits() {
    let content = NumberedLines::new(3);
    let sv = ScrollView::new(Box::new(content));
    let mut leaf = Leaf::new(sv, theme());
    leaf.resize(Size::new(20, 5));
    leaf.render();
    // Only 3 lines rendered, no scrollbar
    assert_row(leaf.contents(), 0, "Line 1");
    assert_row(leaf.contents(), 2, "Line 3");
    let lines = snapshot_full(leaf.contents());
    let last_col: String = lines.iter().map(|l| l.chars().last().unwrap_or(' ')).collect();
    assert!(!last_col.contains('█'));
    assert!(!last_col.contains('░'));
}
