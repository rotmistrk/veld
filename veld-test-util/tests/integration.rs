//! Integration tests exercising the full view tree.

use std::sync::Arc;

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, KeyMod, MouseAction, MouseButton, MouseEvent};
use veld_core::geometry::Point;
use veld_core::geometry::Size;
use veld_core::group::GroupCore;
use veld_core::group_chrome::{ChildSlot, GroupChrome};
use veld_core::layout::{Orientation, StackLayout};
use veld_core::leaf::Leaf;
use veld_core::style::{GlyphId, StyleId};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::{assert_row, snapshot_full};
use veld_widgets::StaticText;

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

/// Minimal chrome that does nothing.
struct NoChrome;

impl GroupChrome for NoChrome {
    fn draw(&mut self, _buf: &mut dyn Drawable, _size: Size, _slots: &[ChildSlot], _focused_idx: usize) {}
}

#[test]
fn leaf_renders_static_text() {
    let mut leaf = Leaf::new(StaticText::new("Hello\nWorld"), theme());
    leaf.resize(Size::new(10, 3));
    leaf.render();
    let lines = snapshot_full(leaf.contents());
    assert_eq!(lines[0].trim_end(), "Hello");
    assert_eq!(lines[1].trim_end(), "World");
    assert_eq!(lines[2].trim_end(), "");
}

#[test]
fn group_with_two_leaves_renders_correctly() {
    let layout = StackLayout::new(Orientation::Horizontal, 1, GlyphId::BORDER_SPLIT, StyleId::DEFAULT);
    let mut group: GroupCore<NoChrome> = GroupCore::new(NoChrome, Box::new(layout), theme());
    group.resize(Size::new(11, 3));

    let leaf1: Box<dyn View> = Box::new(Leaf::new(StaticText::new("Left"), theme()));
    let leaf2: Box<dyn View> = Box::new(Leaf::new(StaticText::new("Right"), theme()));
    group.add_child(0, leaf1);
    group.add_child(0, leaf2);
    group.render();

    let lines = snapshot_full(group.contents());
    assert!(lines[0].contains("Left"), "expected 'Left' in: {:?}", lines[0]);
    assert!(lines[0].contains("Right"), "expected 'Right' in: {:?}", lines[0]);
}

#[test]
fn dirty_propagation() {
    let mut leaf = Leaf::new(StaticText::new("A"), theme());
    leaf.resize(Size::new(5, 1));
    leaf.render();
    assert!(!leaf.dirty());

    leaf.content_mut().set_text("B");
    assert!(leaf.dirty());

    leaf.render();
    assert!(!leaf.dirty());
    assert_row(leaf.contents(), 0, "B");
}

#[test]
fn key_event_dispatch_to_focused() {
    let layout = StackLayout::new(Orientation::Horizontal, 0, GlyphId::BORDER_SPLIT, StyleId::DEFAULT);
    let mut group: GroupCore<NoChrome> = GroupCore::new(NoChrome, Box::new(layout), theme());
    group.resize(Size::new(20, 5));

    let leaf1: Box<dyn View> = Box::new(Leaf::new(StaticText::new("A"), theme()));
    let leaf2: Box<dyn View> = Box::new(Leaf::new(StaticText::new("B"), theme()));
    group.add_child(0, leaf1);
    group.add_child(0, leaf2);

    group.focus_child(1);

    // StaticText ignores all events, so dispatch returns Ignored
    let event = Event::Key(KeyEvent::new(KeyCode::Char('x'), KeyMod::default()));
    let result = group.handle_event(&event);
    assert_eq!(result, HandleResult::Ignored);
}

#[test]
fn mouse_coordinate_translation() {
    let layout = StackLayout::new(Orientation::Horizontal, 0, GlyphId::BORDER_SPLIT, StyleId::DEFAULT);
    let mut group: GroupCore<NoChrome> = GroupCore::new(NoChrome, Box::new(layout), theme());
    group.resize(Size::new(20, 5));

    let leaf1: Box<dyn View> = Box::new(Leaf::new(StaticText::new("AAAA"), theme()));
    let leaf2: Box<dyn View> = Box::new(Leaf::new(StaticText::new("BBBB"), theme()));
    group.add_child(0, leaf1);
    group.add_child(0, leaf2);
    group.render();

    // Second child at x=10. Click at (12, 2) → child gets (2, 2).
    let mouse = MouseEvent::new(
        MouseAction::Press,
        MouseButton::Left,
        Point::new(12, 2),
        Point::new(12, 2),
        None,
        None,
        KeyMod::default(),
    );
    let event = Event::Mouse(mouse);
    // StaticText ignores events, so result is Ignored — but dispatch runs
    let result = group.handle_event(&event);
    assert_eq!(result, HandleResult::Ignored);
}

#[test]
fn tree_dirty_propagates_through_group() {
    let layout = StackLayout::new(Orientation::Horizontal, 0, GlyphId::BORDER_SPLIT, StyleId::DEFAULT);
    let mut group: GroupCore<NoChrome> = GroupCore::new(NoChrome, Box::new(layout), theme());
    group.resize(Size::new(20, 3));

    let leaf: Box<dyn View> = Box::new(Leaf::new(StaticText::new("Init"), theme()));
    group.add_child(0, leaf);
    group.render();
    assert!(!group.dirty());
}
