//! Integration tests for TableView widget.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::assert_row;
use veld_widgets::{Columnar, SimpleTable, SortDir, TableView};

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn sample_table() -> Box<SimpleTable> {
    let rows = vec![
        vec!["Alice".into(), "30".into(), "NYC".into()],
        vec!["Bob".into(), "25".into(), "LA".into()],
        vec!["Carol".into(), "35".into(), "CHI".into()],
    ];
    Box::new(SimpleTable::with_rows(rows, 3))
}

#[test]
fn table_renders_headers_and_data() {
    let tv = TableView::new(sample_table(), &["Name", "Age", "City"], &[6, 4, 5]);
    let mut leaf = Leaf::new(tv, theme());
    leaf.resize(Size::new(20, 5));
    leaf.render();
    assert_row(leaf.contents(), 0, "Name  │Age │City");
    assert_row(leaf.contents(), 1, "Alice │30  │NYC");
    assert_row(leaf.contents(), 2, "Bob   │25  │LA");
    assert_row(leaf.contents(), 3, "Carol │35  │CHI");
}

#[test]
fn table_navigation() {
    let mut tv = TableView::new(sample_table(), &["Name", "Age", "City"], &[6, 4, 5]);
    tv.set_height(5);
    assert_eq!(tv.selected(), 0);
    let _ = tv.handle_event(&key(KeyCode::Down));
    assert_eq!(tv.selected(), 1);
    let _ = tv.handle_event(&key(KeyCode::Down));
    assert_eq!(tv.selected(), 2);
    let _ = tv.handle_event(&key(KeyCode::Up));
    assert_eq!(tv.selected(), 1);
    let _ = tv.handle_event(&key(KeyCode::Home));
    assert_eq!(tv.selected(), 0);
    let _ = tv.handle_event(&key(KeyCode::End));
    assert_eq!(tv.selected(), 2);
}

#[test]
fn table_column_widths() {
    let tv = TableView::new(sample_table(), &["Name", "Age", "City"], &[3, 3, 3]);
    let mut leaf = Leaf::new(tv, theme());
    leaf.resize(Size::new(15, 5));
    leaf.render();
    // "Name" truncated to 3 chars, "Age" to 3, "City" to 3
    assert_row(leaf.contents(), 0, "Nam│Age│Cit");
    assert_row(leaf.contents(), 1, "Ali│30 │NYC");
    assert_row(leaf.contents(), 2, "Bob│25 │LA");
}

#[test]
fn table_sort_indicator() {
    let mut tv = TableView::new(sample_table(), &["Name", "Age", "City"], &[8, 6, 6]);
    tv.set_sort(1, SortDir::Asc);
    let mut leaf = Leaf::new(tv, theme());
    leaf.resize(Size::new(25, 5));
    leaf.render();
    // Age column should show ▲
    assert_row(leaf.contents(), 0, "Name    │Age▲  │City");

    leaf.content_mut().set_sort(1, SortDir::Desc);
    leaf.render();
    assert_row(leaf.contents(), 0, "Name    │Age▼  │City");
}

#[test]
fn table_scroll() {
    let rows: Vec<Vec<String>> = (0..10).map(|i| vec![format!("R{i}"), format!("{i}")]).collect();
    let items = Box::new(SimpleTable::with_rows(rows, 2));
    let mut tv = TableView::new(items, &["Name", "Val"], &[4, 4]);
    // height=4 means 1 header + 3 data rows visible
    tv.set_height(4);
    for _ in 0..5 {
        let _ = tv.handle_event(&key(KeyCode::Down));
    }
    assert_eq!(tv.selected(), 5);
    // scroll_offset should have moved so selected is visible
    // data_h = 3, so scroll_offset = 5 - 3 + 1 = 3
    let mut leaf = Leaf::new(tv, theme());
    leaf.resize(Size::new(12, 4));
    leaf.render();
    // Row 1 should show data at scroll_offset (row 3)
    assert_row(leaf.contents(), 1, "R3  │3");
    assert_row(leaf.contents(), 2, "R4  │4");
    assert_row(leaf.contents(), 3, "R5  │5");
}

#[test]
fn table_set_column_width() {
    let mut tv = TableView::new(sample_table(), &["Name", "Age", "City"], &[6, 4, 5]);
    tv.set_column_width(0, 4);
    let mut leaf = Leaf::new(tv, theme());
    leaf.resize(Size::new(20, 5));
    leaf.render();
    assert_row(leaf.contents(), 0, "Name│Age │City");
    assert_row(leaf.contents(), 1, "Alic│30  │NYC");
}

#[test]
fn table_empty() {
    let items = Box::new(SimpleTable::new(3));
    let tv = TableView::new(items, &["A", "B", "C"], &[3, 3, 3]);
    let mut leaf = Leaf::new(tv, theme());
    leaf.resize(Size::new(15, 5));
    leaf.render();
    assert_row(leaf.contents(), 0, "A  │B  │C");
    assert_row(leaf.contents(), 1, "");
    // Navigation on empty should not crash
    let _ = leaf.handle_event(&key(KeyCode::Down));
    let _ = leaf.handle_event(&key(KeyCode::Up));
    leaf.render();
}
