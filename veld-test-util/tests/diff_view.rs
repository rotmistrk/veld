//! Integration tests for DiffView.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_edit::diff::DiffModel;
use veld_test_util::snapshot;
use veld_widgets::DiffView;

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn char_key(c: char) -> Event {
    Event::Key(KeyEvent::new(KeyCode::Char(c), KeyMod::default()))
}

#[test]
fn diff_view_renders_hunks() {
    let model = DiffModel::compute("a\nb\nc\n", "a\nX\nc\n", 1);
    let view = DiffView::new(model);
    let mut leaf = Leaf::new(view, theme());
    leaf.resize(Size::new(40, 10));
    leaf.render();
    let lines = snapshot(leaf.contents(), 0, 0, 40, 5);
    // First line should be hunk header
    assert!(lines[0].contains("@@"), "expected hunk header: {}", lines[0]);
    // Should have a removed line
    assert!(lines.iter().any(|l| l.contains("-b")), "missing removed line");
    // Should have an added line
    assert!(lines.iter().any(|l| l.contains("+X")), "missing added line");
}

#[test]
fn diff_view_no_differences() {
    let model = DiffModel::compute("same\n", "same\n", 3);
    let view = DiffView::new(model);
    let mut leaf = Leaf::new(view, theme());
    leaf.resize(Size::new(30, 5));
    leaf.render();
    let lines = snapshot(leaf.contents(), 0, 0, 30, 1);
    assert!(lines[0].contains("No differences"), "got: {}", lines[0]);
}

#[test]
fn diff_view_scroll() {
    let old: String = (0..20).map(|i| format!("line{i}\n")).collect();
    let mut new = old.clone();
    new.push_str("extra\n");
    let model = DiffModel::compute(&old, &new, 3);
    let view = DiffView::new(model);
    let mut leaf = Leaf::new(view, theme());
    leaf.resize(Size::new(40, 5));
    leaf.render();
    let before = snapshot(leaf.contents(), 0, 0, 40, 1);
    leaf.content_mut().handle_event(&key(KeyCode::Down));
    leaf.render();
    let after = snapshot(leaf.contents(), 0, 0, 40, 1);
    // Content should shift after scroll
    assert_ne!(before, after);
}

#[test]
fn diff_view_accept_hunk() {
    let model = DiffModel::compute("a\nb\n", "a\nX\n", 1);
    let mut view = DiffView::new(model);
    assert_eq!(view.model().hunk_count(), 1);
    view.accept_current();
    assert_eq!(view.model().hunk_count(), 0);
}

#[test]
fn diff_view_hunk_navigation() {
    let old = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\n";
    let new = "a\nX\nc\nd\ne\nf\ng\nh\nY\nj\n";
    let model = DiffModel::compute(old, new, 0);
    let mut view = DiffView::new(model);
    assert_eq!(view.model().current_hunk(), 0);
    view.handle_event(&char_key(']'));
    assert_eq!(view.model().current_hunk(), 1);
    view.handle_event(&char_key('['));
    assert_eq!(view.model().current_hunk(), 0);
}
