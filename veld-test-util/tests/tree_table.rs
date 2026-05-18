//! Integration tests for TreeTableView widget.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::assert_row;
use veld_widgets::{Columnar, SimpleTreeTable, TreeNode, TreeTableSource, TreeTableView};

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

/// Build tree:
/// Root1 (depth 0, has_children)
///   Child1 (depth 1, leaf)
///   Child2 (depth 1, leaf)
/// Root2 (depth 0, leaf)
fn make_source() -> Box<SimpleTreeTable> {
    let nodes = vec![
        TreeNode::new("Root1", 0, true),
        TreeNode::new("Child1", 1, false),
        TreeNode::new("Child2", 1, false),
        TreeNode::new("Root2", 0, false),
    ];
    let cells = vec![
        vec!["10".into(), "A".into()],
        vec!["20".into(), "B".into()],
        vec!["30".into(), "C".into()],
        vec!["40".into(), "D".into()],
    ];
    Box::new(SimpleTreeTable::new(nodes, cells, 2))
}

#[test]
fn tree_table_renders_headers() {
    let tv = TreeTableView::new(make_source(), &["Name", "Size", "Type"], &[12, 5, 5]);
    let mut leaf = Leaf::new(tv, theme());
    leaf.resize(Size::new(25, 6));
    leaf.render();
    assert_row(leaf.contents(), 0, "Name        │Size │Type");
}

#[test]
fn tree_table_renders_tree_column() {
    let mut src = make_source();
    src.expand(0);
    let tv = TreeTableView::new(src, &["Name", "Size", "Type"], &[12, 5, 5]);
    let mut leaf = Leaf::new(tv, theme());
    leaf.resize(Size::new(25, 6));
    leaf.render();
    // Root1 expanded
    assert_row(leaf.contents(), 1, "▼ Root1     │10   │A");
    // Child1 at depth 1
    assert_row(leaf.contents(), 2, "    Child1  │20   │B");
    // Child2 at depth 1
    assert_row(leaf.contents(), 3, "    Child2  │30   │C");
    // Root2 leaf
    assert_row(leaf.contents(), 4, "  Root2     │40   │D");
}

#[test]
fn tree_table_renders_extra_columns() {
    let tv = TreeTableView::new(make_source(), &["Name", "Size", "Type"], &[12, 5, 5]);
    let mut leaf = Leaf::new(tv, theme());
    leaf.resize(Size::new(25, 6));
    leaf.render();
    // Root1 collapsed, Root2 visible
    assert_row(leaf.contents(), 1, "▶ Root1     │10   │A");
    assert_row(leaf.contents(), 2, "  Root2     │40   │D");
}

#[test]
fn tree_table_expand_collapse() {
    let mut tv = TreeTableView::new(make_source(), &["Name", "Size", "Type"], &[12, 5, 5]);
    tv.set_height(6);
    assert_eq!(tv.source().visible_count(), 2); // Root1, Root2
                                                // Expand Root1
    let _ = tv.handle_event(&key(KeyCode::Enter));
    assert_eq!(tv.source().visible_count(), 4);
    // Collapse Root1
    let _ = tv.handle_event(&key(KeyCode::Enter));
    assert_eq!(tv.source().visible_count(), 2);
}

#[test]
fn tree_table_navigation() {
    let mut src = make_source();
    src.expand(0);
    let mut tv = TreeTableView::new(src, &["Name", "Size", "Type"], &[12, 5, 5]);
    tv.set_height(6);
    assert_eq!(tv.selected(), 0);
    let _ = tv.handle_event(&key(KeyCode::Down));
    assert_eq!(tv.selected(), 1);
    let _ = tv.handle_event(&key(KeyCode::Down));
    assert_eq!(tv.selected(), 2);
    // Left on leaf → parent
    let _ = tv.handle_event(&key(KeyCode::Left));
    assert_eq!(tv.selected(), 0);
    // Right on expanded → move to child
    let _ = tv.handle_event(&key(KeyCode::Right));
    assert_eq!(tv.selected(), 1);
}

#[test]
fn tree_table_column_resize() {
    let mut tv = TreeTableView::new(make_source(), &["Name", "Size", "Type"], &[12, 5, 5]);
    tv.set_column_width(0, 8);
    let mut leaf = Leaf::new(tv, theme());
    leaf.resize(Size::new(20, 5));
    leaf.render();
    assert_row(leaf.contents(), 0, "Name    │Size │Type");
    assert_row(leaf.contents(), 1, "▶ Root1 │10   │A");
}
