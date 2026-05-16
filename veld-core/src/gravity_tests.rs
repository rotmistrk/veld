//! Tests for Gravity in StackLayout.

use crate::geometry::{Point, Size};
use crate::layout::{Gravity, Layout, Orientation, SizeHint, StackLayout, Stretch};
use crate::style::{GlyphId, StyleId};

#[test]
fn stack_h_gravity_center_cross_axis() {
    let mut layout = StackLayout::new(Orientation::Horizontal, 0, GlyphId::BORDER_WINDOW, StyleId::DEFAULT);
    let hints =
        [SizeHint::new(Size::new(10, 4), Size::new(10, 4), None, Stretch::new(1, 0)).with_gravity(Gravity::Center)];
    let result = layout.compute(Size::new(20, 10), &hints);
    assert_eq!(result.slots()[0].origin(), Point::new(0, 3));
    assert_eq!(result.slots()[0].size(), Size::new(20, 4));
}

#[test]
fn stack_h_gravity_se() {
    let mut layout = StackLayout::new(Orientation::Horizontal, 0, GlyphId::BORDER_WINDOW, StyleId::DEFAULT);
    let hints = [SizeHint::new(Size::new(5, 3), Size::new(5, 3), None, Stretch::new(1, 0)).with_gravity(Gravity::SE)];
    let result = layout.compute(Size::new(20, 10), &hints);
    assert_eq!(result.slots()[0].origin(), Point::new(0, 7));
    assert_eq!(result.slots()[0].size(), Size::new(20, 3));
}

#[test]
fn stack_v_gravity_e() {
    let mut layout = StackLayout::new(Orientation::Vertical, 0, GlyphId::BORDER_WINDOW, StyleId::DEFAULT);
    let hints = [SizeHint::new(Size::new(8, 5), Size::new(8, 5), None, Stretch::new(0, 1)).with_gravity(Gravity::E)];
    let result = layout.compute(Size::new(20, 10), &hints);
    assert_eq!(result.slots()[0].origin(), Point::new(12, 0));
    assert_eq!(result.slots()[0].size(), Size::new(8, 10));
}

#[test]
fn stack_gravity_fill_is_default() {
    let mut layout = StackLayout::new(Orientation::Horizontal, 0, GlyphId::BORDER_WINDOW, StyleId::DEFAULT);
    let hints = [SizeHint::new(
        Size::new(5, 3),
        Size::new(5, 3),
        None,
        Stretch::new(1, 0),
    )];
    let result = layout.compute(Size::new(20, 10), &hints);
    assert_eq!(result.slots()[0].origin(), Point::new(0, 0));
    assert_eq!(result.slots()[0].size(), Size::new(20, 10));
}
