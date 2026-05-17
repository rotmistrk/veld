//! Integration tests for Filterable trait on ListView.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::assert_row;
use veld_widgets::{Filterable, ListView, StringItems};

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn fruit_items() -> Box<StringItems> {
    Box::new(StringItems::new(vec![
        "Apple".into(),
        "Banana".into(),
        "Grape".into(),
        "Apricot".into(),
        "Cherry".into(),
    ]))
}

#[test]
fn filter_narrows_visible() {
    let mut lv = ListView::new(fruit_items());
    lv.set_height(10);
    lv.set_filter("ap");
    assert_eq!(lv.visible_count(), 3); // Apple, Grape, Apricot
    assert_eq!(lv.visible_to_item(0), 0); // Apple
    assert_eq!(lv.visible_to_item(1), 2); // Grape
    assert_eq!(lv.visible_to_item(2), 3); // Apricot
}

#[test]
fn clear_filter_shows_all() {
    let mut lv = ListView::new(fruit_items());
    lv.set_height(10);
    lv.set_filter("ap");
    assert_eq!(lv.visible_count(), 3);
    lv.clear_filter();
    assert_eq!(lv.visible_count(), 5);
}

#[test]
fn filter_case_insensitive() {
    let mut lv = ListView::new(fruit_items());
    lv.set_height(10);
    lv.set_filter("AP");
    assert_eq!(lv.visible_count(), 3); // Apple, Grape, Apricot
    lv.set_filter("cherry");
    assert_eq!(lv.visible_count(), 1);
    assert_eq!(lv.visible_to_item(0), 4);
}

#[test]
fn selection_resets_on_filter() {
    let mut lv = ListView::new(fruit_items());
    lv.set_height(10);
    lv.set_selected(3);
    assert_eq!(lv.selected(), 3);
    lv.set_filter("an");
    assert_eq!(lv.selected(), 0);
}

#[test]
fn navigation_respects_filter() {
    let mut lv = ListView::new(fruit_items());
    lv.set_height(10);
    lv.set_filter("a"); // Apple, Banana, Grape, Apricot → 4 matches
    let count = lv.visible_count();
    // Move down to end
    for _ in 0..count + 2 {
        let _ = lv.handle_event(&key(KeyCode::Down));
    }
    assert_eq!(lv.selected(), count - 1); // clamped at last visible
                                          // Move up past start
    for _ in 0..count + 2 {
        let _ = lv.handle_event(&key(KeyCode::Up));
    }
    assert_eq!(lv.selected(), 0);
}

#[test]
fn visible_to_item_mapping() {
    let mut lv = ListView::new(fruit_items());
    lv.set_height(10);
    lv.set_filter("r"); // Grape, Apricot, Cherry → indices 2, 3, 4
    assert_eq!(lv.visible_count(), 3);
    assert_eq!(lv.visible_to_item(0), 2);
    assert_eq!(lv.visible_to_item(1), 3);
    assert_eq!(lv.visible_to_item(2), 4);
    assert_eq!(lv.item_to_visible(2), Some(0));
    assert_eq!(lv.item_to_visible(3), Some(1));
    assert_eq!(lv.item_to_visible(0), None); // Apple filtered out
}

#[test]
fn empty_filter_result() {
    let mut lv = ListView::new(fruit_items());
    lv.set_height(5);
    lv.set_filter("zzz");
    assert_eq!(lv.visible_count(), 0);
    // Navigation on empty filter should not crash
    let _ = lv.handle_event(&key(KeyCode::Down));
    let _ = lv.handle_event(&key(KeyCode::Up));
    let _ = lv.handle_event(&key(KeyCode::Home));
    let _ = lv.handle_event(&key(KeyCode::End));
    // Render should not crash
    let mut leaf = Leaf::new(ListView::new(fruit_items()), theme());
    leaf.resize(Size::new(20, 5));
    leaf.content_mut().set_filter("zzz");
    leaf.render();
    assert_row(leaf.contents(), 0, "");
}
