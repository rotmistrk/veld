//! Integration tests for SideBySideDiff.

use std::sync::Arc;

use veld_core::geometry::Size;
use veld_core::leaf::Leaf;
use veld_core::style::StyleId;
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_edit::diff::DiffModel;
use veld_test_util::snapshot;
use veld_widgets::SideBySideDiff;

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

#[test]
fn side_by_side_renders_divider() {
    let model = DiffModel::compute("a\nb\n", "a\nX\n", 1);
    let view = SideBySideDiff::new(model);
    let mut leaf = Leaf::new(view, theme());
    leaf.resize(Size::new(41, 5));
    leaf.render();
    let cells = leaf.contents().cells();
    // Divider at col 20 (half of 41-1=40 → 20)
    assert_eq!(cells[20].ch(), '│');
}

#[test]
fn side_by_side_shows_old_and_new() {
    let model = DiffModel::compute("hello\n", "world\n", 0);
    let view = SideBySideDiff::new(model);
    let mut leaf = Leaf::new(view, theme());
    leaf.resize(Size::new(41, 5));
    leaf.render();
    let lines = snapshot(leaf.contents(), 0, 0, 41, 3);
    // Left should have "hello" (removed), right should have "world" (added)
    let has_hello = lines.iter().any(|l| l.contains("hello"));
    let has_world = lines.iter().any(|l| l.contains("world"));
    assert!(has_hello, "missing old text on left: {:?}", lines);
    assert!(has_world, "missing new text on right: {:?}", lines);
}

#[test]
fn side_by_side_no_changes() {
    let model = DiffModel::compute("same\n", "same\n", 3);
    let view = SideBySideDiff::new(model);
    let mut leaf = Leaf::new(view, theme());
    leaf.resize(Size::new(41, 3));
    leaf.render();
    let lines = snapshot(leaf.contents(), 0, 0, 41, 1);
    assert!(lines[0].contains("no changes"), "got: {}", lines[0]);
}
