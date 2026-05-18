//! Integration tests for SplitContainer.

use veld_core::geometry::Size;
use veld_widgets::{SplitContainer, SplitDir};

#[test]
fn vertical_split_sizes() {
    let split = SplitContainer::vertical().with_ratio(0.5);
    let (left, right) = split.pane_sizes(Size::new(81, 24)); // 81 - 1 divider = 80
    assert_eq!(left.w() + right.w(), 80);
    assert_eq!(left.h(), 24);
    assert_eq!(right.h(), 24);
}

#[test]
fn horizontal_split_sizes() {
    let split = SplitContainer::horizontal().with_ratio(0.5);
    let (top, bot) = split.pane_sizes(Size::new(80, 25)); // 25 - 1 divider = 24
    assert_eq!(top.h() + bot.h(), 24);
    assert_eq!(top.w(), 80);
    assert_eq!(bot.w(), 80);
}

#[test]
fn vertical_split_origins() {
    let split = SplitContainer::vertical().with_ratio(0.5);
    let (o1, o2) = split.pane_origins(Size::new(81, 24));
    assert_eq!(o1.x(), 0);
    assert_eq!(o1.y(), 0);
    // Second pane starts after left pane + 1 divider col
    let (left, _) = split.pane_sizes(Size::new(81, 24));
    assert_eq!(o2.x(), left.w() + 1);
    assert_eq!(o2.y(), 0);
}

#[test]
fn ratio_clamped() {
    let split = SplitContainer::vertical().with_ratio(0.0);
    assert!(split.ratio() >= 0.1);
    let split = SplitContainer::vertical().with_ratio(1.0);
    assert!(split.ratio() <= 0.9);
}

#[test]
fn min_size_respected() {
    let split = SplitContainer::vertical().with_ratio(0.01).with_min_size(5);
    let (left, right) = split.pane_sizes(Size::new(21, 10)); // 20 usable
    assert!(left.w() >= 5);
    assert!(right.w() >= 5);
}

#[test]
fn toggle_direction() {
    let mut split = SplitContainer::vertical();
    assert_eq!(split.direction(), SplitDir::Vertical);
    split.toggle_direction();
    assert_eq!(split.direction(), SplitDir::Horizontal);
    split.toggle_direction();
    assert_eq!(split.direction(), SplitDir::Vertical);
}

#[test]
fn grow_shrink() {
    let mut split = SplitContainer::vertical().with_ratio(0.5);
    split.set_ratio(0.6);
    assert!((split.ratio() - 0.6).abs() < 0.01);
    split.set_ratio(0.95); // clamped to 0.9
    assert!((split.ratio() - 0.9).abs() < 0.01);
}
