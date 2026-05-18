//! Integration tests for TabBar widget.

use std::sync::Arc;

use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::style::StyleId;
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::assert_row;
use veld_widgets::TabBar;

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn ctrl_key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::new(true, false, false)))
}

fn ctrl_shift_key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::new(true, false, true)))
}

fn make_bar(labels: &[&str]) -> TabBar {
    let mut bar = TabBar::new();
    for l in labels {
        bar.add_tab(l, false);
    }
    bar
}

#[test]
fn tab_bar_renders_all_tabs() {
    let mut leaf = Leaf::new(make_bar(&["One", "Two", "Three"]), theme());
    leaf.resize(Size::new(40, 1));
    leaf.render();
    assert_row(leaf.contents(), 0, "│One│Two│Three│");
}

#[test]
fn tab_bar_active_highlighted() {
    let mut bar = make_bar(&["A", "B", "C"]);
    bar.set_active(1);
    let mut leaf = Leaf::new(bar, theme());
    leaf.resize(Size::new(20, 1));
    leaf.render();
    let cells = leaf.contents().cells();
    // "│A│B│C│" — B starts at col 3 (│A│B)
    // col 0: │ for A (active=1, so A is DEFAULT)
    assert_eq!(cells[0].style(), StyleId::DEFAULT);
    // col 2: │ for B (active tab)
    assert_eq!(cells[2].style(), StyleId::SELECTION);
    // col 3: B char
    assert_eq!(cells[3].style(), StyleId::SELECTION);
}

#[test]
fn tab_bar_overflow() {
    let mut bar = make_bar(&["Alpha", "Beta", "Gamma", "Delta", "Epsilon"]);
    bar.set_active(0);
    let mut leaf = Leaf::new(bar, theme());
    leaf.resize(Size::new(15, 1));
    leaf.render();
    let lines = veld_test_util::snapshot(leaf.contents(), 0, 0, 15, 1);
    let row = &lines[0];
    // Active tab "Alpha" must be visible
    assert!(row.contains("Alpha"), "active tab missing: {row}");
    // Overflow indicator must be present
    assert!(row.contains('▾'), "overflow indicator missing: {row}");
}

#[test]
fn tab_bar_next_prev() {
    let mut bar = make_bar(&["A", "B", "C"]);
    assert_eq!(bar.active(), 0);
    let _ = bar.handle_event(&key(KeyCode::Right));
    assert_eq!(bar.active(), 1);
    let _ = bar.handle_event(&key(KeyCode::Right));
    assert_eq!(bar.active(), 2);
    // Wraps forward
    let _ = bar.handle_event(&key(KeyCode::Right));
    assert_eq!(bar.active(), 0);
    // Wraps backward
    let _ = bar.handle_event(&key(KeyCode::Left));
    assert_eq!(bar.active(), 2);
    // Ctrl+Tab
    let _ = bar.handle_event(&ctrl_key(KeyCode::Tab));
    assert_eq!(bar.active(), 0);
    // Ctrl+Shift+Tab
    let _ = bar.handle_event(&ctrl_shift_key(KeyCode::Tab));
    assert_eq!(bar.active(), 2);
}

#[test]
fn tab_bar_close() {
    let mut bar = TabBar::new();
    bar.add_tab("X", true);
    bar.add_tab("Y", true);
    bar.add_tab("Z", true);
    bar.set_active(1);
    let result = bar.handle_event(&ctrl_key(KeyCode::Char('w')));
    assert_eq!(result, HandleResult::Consumed);
    assert_eq!(bar.tab_count(), 2);
    assert_eq!(bar.tab_label(0), "X");
    assert_eq!(bar.tab_label(1), "Z");
    // Active adjusts
    assert!(bar.active() <= 1);
}

#[test]
fn tab_bar_add_remove() {
    let mut bar = TabBar::new();
    let i0 = bar.add_tab("First", false);
    let i1 = bar.add_tab("Second", false);
    let _i2 = bar.add_tab("Third", false);
    assert_eq!(bar.tab_count(), 3);
    assert_eq!(i0, 0);
    assert_eq!(i1, 1);
    bar.remove_tab(1);
    assert_eq!(bar.tab_count(), 2);
    assert_eq!(bar.tab_label(0), "First");
    assert_eq!(bar.tab_label(1), "Third");
}

#[test]
fn tab_bar_empty() {
    let mut leaf = Leaf::new(TabBar::new(), theme());
    leaf.resize(Size::new(20, 1));
    leaf.render();
    assert_row(leaf.contents(), 0, "│");
    // Navigation on empty bar should not crash
    let _ = leaf.content_mut().handle_event(&key(KeyCode::Right));
    let _ = leaf.content_mut().handle_event(&key(KeyCode::Left));
    leaf.render();
}

#[test]
fn tab_bar_lru_order() {
    use veld_widgets::LruOrder;
    let mut bar = TabBar::new().with_order(Box::new(LruOrder));
    bar.add_tab("A", false);
    bar.add_tab("B", false);
    bar.add_tab("C", false);
    // LRU: new tabs insert at front, so order is [C, B, A] (indices [2,1,0])
    // Activate B → B moves to front
    bar.set_active(1);
    // Now next_tab from B should go to C (second in LRU order)
    bar.next_tab();
    assert_eq!(bar.active(), 2); // C
}

#[test]
fn tab_bar_dirty_indicator() {
    let mut bar = TabBar::new();
    bar.add_tab("File.rs", false);
    bar.set_dirty(0, true);
    assert!(bar.is_dirty(0));
    let mut leaf = Leaf::new(bar, theme());
    leaf.resize(Size::new(20, 1));
    leaf.render();
    let lines = veld_test_util::snapshot(leaf.contents(), 0, 0, 20, 1);
    assert!(lines[0].contains('•'), "dirty indicator missing: {}", lines[0]);
}

#[test]
fn tab_bar_alt_n_activates() {
    let mut bar = TabBar::new().with_show_index(true);
    bar.add_tab("A", false);
    bar.add_tab("B", false);
    bar.add_tab("C", false);
    bar.set_active(0);
    // M-1 should activate the first non-active tab in order (B)
    let alt1 = Event::Key(KeyEvent::new(KeyCode::Char('1'), KeyMod::new(false, true, false)));
    let result = bar.handle_event(&alt1);
    assert_eq!(result, HandleResult::Consumed);
    assert_eq!(bar.active(), 1);
}
