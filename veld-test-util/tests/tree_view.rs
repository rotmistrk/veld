//! Integration tests for TreeView widget.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::assert_row;
use veld_widgets::{SimpleTree, TreeItemSource, TreeNode, TreeView};

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

/// Build a simple tree:
/// Root1 (depth 0, has_children)
///   Child1 (depth 1, leaf)
///   Child2 (depth 1, has_children)
///     Grandchild (depth 2, leaf)
/// Root2 (depth 0, leaf)
fn make_tree() -> Box<SimpleTree> {
    let nodes = vec![
        TreeNode::new("Root1", 0, true),
        TreeNode::new("Child1", 1, false),
        TreeNode::new("Child2", 1, true),
        TreeNode::new("Grandchild", 2, false),
        TreeNode::new("Root2", 0, false),
    ];
    Box::new(SimpleTree::new(nodes))
}

#[test]
fn tree_renders_with_indent() {
    let mut tree = make_tree();
    tree.expand(0);
    let tv = TreeView::new(tree);
    let mut leaf = Leaf::new(tv, theme());
    leaf.resize(Size::new(30, 5));
    leaf.render();
    assert_row(leaf.contents(), 0, "▼ Root1");
    assert_row(leaf.contents(), 1, "    Child1");
    assert_row(leaf.contents(), 2, "  ▶ Child2");
    assert_row(leaf.contents(), 3, "  Root2");
}

#[test]
fn collapse_hides_children() {
    let mut tree = make_tree();
    tree.expand(0);
    let mut tv = TreeView::new(tree);
    tv.set_height(10);
    assert_eq!(tv.source().visible_count(), 4);
    let _ = tv.handle_event(&key(KeyCode::Enter));
    assert_eq!(tv.source().visible_count(), 2);
}

#[test]
fn expand_shows_children() {
    let tv_source = make_tree();
    let mut tv = TreeView::new(tv_source);
    tv.set_height(10);
    assert_eq!(tv.source().visible_count(), 2);
    let _ = tv.handle_event(&key(KeyCode::Enter));
    assert_eq!(tv.source().visible_count(), 4);
}

#[test]
fn left_collapses_or_moves_to_parent() {
    let mut tree = make_tree();
    tree.expand(0);
    let mut tv = TreeView::new(tree);
    tv.set_height(10);
    let _ = tv.handle_event(&key(KeyCode::Left));
    assert_eq!(tv.source().visible_count(), 2);

    let _ = tv.handle_event(&key(KeyCode::Enter));
    tv.set_selected(1);
    let _ = tv.handle_event(&key(KeyCode::Left));
    assert_eq!(tv.selected(), 0);
}

#[test]
fn right_expands_or_moves_to_child() {
    let tv_source = make_tree();
    let mut tv = TreeView::new(tv_source);
    tv.set_height(10);
    let _ = tv.handle_event(&key(KeyCode::Right));
    assert_eq!(tv.source().visible_count(), 4);
    let _ = tv.handle_event(&key(KeyCode::Right));
    assert_eq!(tv.selected(), 1);
}

#[test]
fn navigation_skips_hidden() {
    let mut tree = make_tree();
    tree.expand(0);
    let mut tv = TreeView::new(tree);
    tv.set_height(10);
    let _ = tv.handle_event(&key(KeyCode::Enter));
    let _ = tv.handle_event(&key(KeyCode::Down));
    assert_eq!(tv.selected(), 1);
    assert_eq!(tv.source().label(1), "Root2");
}

#[test]
fn toggle_on_leaf_does_nothing() {
    let tv_source = make_tree();
    let mut tv = TreeView::new(tv_source);
    tv.set_height(10);
    tv.set_selected(1);
    let len_before = tv.source().visible_count();
    let _ = tv.handle_event(&key(KeyCode::Enter));
    assert_eq!(tv.source().visible_count(), len_before);
    assert_eq!(tv.selected(), 1);
}
