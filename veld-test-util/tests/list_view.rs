//! Integration tests for ListView widget.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::style::StyleId;
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::assert_row;
use veld_widgets::{ListView, StringItems};

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn make_items(n: usize) -> Box<StringItems> {
    let items: Vec<String> = (0..n).map(|i| format!("Item {i}")).collect();
    Box::new(StringItems::new(items))
}

#[test]
fn list_view_renders_items() {
    let mut leaf = Leaf::new(ListView::new(make_items(5)), theme());
    leaf.resize(Size::new(20, 5));
    leaf.render();
    assert_row(leaf.contents(), 0, "Item 0");
    assert_row(leaf.contents(), 1, "Item 1");
    assert_row(leaf.contents(), 2, "Item 2");
    assert_row(leaf.contents(), 3, "Item 3");
    assert_row(leaf.contents(), 4, "Item 4");
}

#[test]
fn list_view_selection_moves() {
    let mut leaf = Leaf::new(ListView::new(make_items(5)), theme());
    leaf.resize(Size::new(20, 5));
    leaf.render();
    // Initially item 0 is selected
    let cells = leaf.contents().cells();
    let w = leaf.contents().width() as usize;
    assert_eq!(cells[0].style(), StyleId::SELECTION);
    assert_eq!(cells[w].style(), StyleId::DEFAULT);

    // Move down via content_mut to mark dirty
    let _ = leaf.content_mut().handle_event(&key(KeyCode::Down));
    leaf.render();
    let cells = leaf.contents().cells();
    assert_eq!(cells[0].style(), StyleId::DEFAULT);
    assert_eq!(cells[w].style(), StyleId::SELECTION);
}

#[test]
fn list_view_home_end() {
    let mut lv = ListView::new(make_items(10));
    lv.set_height(5);
    let _ = lv.handle_event(&key(KeyCode::End));
    assert_eq!(lv.selected(), 9);
    let _ = lv.handle_event(&key(KeyCode::Home));
    assert_eq!(lv.selected(), 0);
}

#[test]
fn list_view_scroll_on_overflow() {
    let mut lv = ListView::new(make_items(20));
    lv.set_height(5);
    for _ in 0..6 {
        let _ = lv.handle_event(&key(KeyCode::Down));
    }
    assert_eq!(lv.selected(), 6);
    assert_eq!(lv.scroll_offset(), 2);
}

#[test]
fn list_view_page_up_down() {
    let mut lv = ListView::new(make_items(20));
    lv.set_height(5);
    let _ = lv.handle_event(&key(KeyCode::PageDown));
    assert_eq!(lv.selected(), 5);
    let _ = lv.handle_event(&key(KeyCode::PageDown));
    assert_eq!(lv.selected(), 10);
    let _ = lv.handle_event(&key(KeyCode::PageUp));
    assert_eq!(lv.selected(), 5);
}

#[test]
fn list_view_empty_list() {
    let mut leaf = Leaf::new(ListView::new(make_items(0)), theme());
    leaf.resize(Size::new(20, 5));
    leaf.render();
    assert_row(leaf.contents(), 0, "");
    // Navigation on empty list should not crash
    let _ = leaf.handle_event(&key(KeyCode::Down));
    let _ = leaf.handle_event(&key(KeyCode::Up));
    leaf.render();
}

#[test]
fn list_view_single_item() {
    let mut lv = ListView::new(make_items(1));
    lv.set_height(5);
    let _ = lv.handle_event(&key(KeyCode::Up));
    assert_eq!(lv.selected(), 0);
    let _ = lv.handle_event(&key(KeyCode::Down));
    assert_eq!(lv.selected(), 0);
}
