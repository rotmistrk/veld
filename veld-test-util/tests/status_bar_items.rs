//! Integration tests for the new StatusBar (LeafContent with StatusItemContent items).

use std::sync::Arc;

use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::{assert_row, snapshot};
use veld_widgets::{ClockItem, ContextItem, Gravity, KeyLabelItem, StatusBar, StatusItemContent};

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn ctrl(ch: char) -> Event {
    Event::Key(KeyEvent::new(KeyCode::Char(ch), KeyMod::new(true, false, false)))
}

#[test]
fn status_bar_renders_left_items() {
    let mut bar = StatusBar::new();
    bar.add(
        KeyLabelItem::new(KeyEvent::new(KeyCode::F(1), KeyMod::default()), 100, "F1:Help"),
        Gravity::Left,
    );
    bar.add(
        KeyLabelItem::new(KeyEvent::new(KeyCode::F(2), KeyMod::default()), 101, "F2:Save"),
        Gravity::Left,
    );
    let mut leaf = Leaf::new(bar, theme());
    leaf.resize(Size::new(40, 1));
    leaf.render();
    let snap = snapshot(leaf.contents(), 0, 0, 16, 1);
    assert_eq!(snap[0], "F1:Help F2:Save ");
}

#[test]
fn status_bar_renders_right_items() {
    let mut bar = StatusBar::new();
    bar.add(ContextItem::new("Ln 1", 500), Gravity::Right);
    let mut leaf = Leaf::new(bar, theme());
    leaf.resize(Size::new(20, 1));
    leaf.render();
    let snap = snapshot(leaf.contents(), 15, 0, 4, 1);
    assert_eq!(snap[0], "Ln 1");
}

#[test]
fn status_bar_key_label_emits_command() {
    let mut bar = StatusBar::new();
    bar.add(
        KeyLabelItem::new(
            KeyEvent::new(KeyCode::Char('h'), KeyMod::new(true, false, false)),
            42,
            "C-h",
        ),
        Gravity::Left,
    );
    let result = bar.handle_event(&ctrl('h'));
    assert_eq!(result, HandleResult::Consumed);
    let cmds = bar.drain_commands();
    assert_eq!(cmds.len(), 1);
    assert_eq!(cmds[0].0, 42);
}

#[test]
fn status_bar_hidden_item_handles_key() {
    let mut bar = StatusBar::new();
    bar.add(
        KeyLabelItem::hidden(KeyEvent::new(KeyCode::Char('q'), KeyMod::new(true, false, false)), 99),
        Gravity::Left,
    );
    // Hidden item has zero width
    assert_eq!(bar.handle_event(&ctrl('q')), HandleResult::Consumed);
    let cmds = bar.drain_commands();
    assert_eq!(cmds.len(), 1);
    assert_eq!(cmds[0].0, 99);
}

#[test]
fn status_bar_tick_updates_clock() {
    let mut bar = StatusBar::new();
    bar.add(ClockItem::new(1).with_format(|| "12:34".to_string()), Gravity::Right);
    bar.tick();
    let mut leaf = Leaf::new(bar, theme());
    leaf.resize(Size::new(20, 1));
    leaf.render();
    let snap = snapshot(leaf.contents(), 14, 0, 5, 1);
    assert_eq!(snap[0], "12:34");
}
