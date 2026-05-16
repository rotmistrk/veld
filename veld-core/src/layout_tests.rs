use crate::geometry::{Point, Size};
use crate::layout::{FixedLayout, Layout, Orientation, PackLayout, PackSide, SizeHint, StackLayout, Stretch};
use crate::style::{GlyphId, StyleId};

fn glyph() -> GlyphId {
    GlyphId::BORDER_SPLIT
}
fn style() -> StyleId {
    StyleId::BORDER
}

fn hint(min_w: u16, min_h: u16, pref_w: u16, pref_h: u16, sh: u16, sv: u16) -> SizeHint {
    SizeHint::new(
        Size::new(min_w, min_h),
        Size::new(pref_w, pref_h),
        None,
        Stretch::new(sh, sv),
    )
}

fn hint_max(min_w: u16, min_h: u16, pref_w: u16, pref_h: u16, max_w: u16, max_h: u16, sh: u16, sv: u16) -> SizeHint {
    SizeHint::new(
        Size::new(min_w, min_h),
        Size::new(pref_w, pref_h),
        Some(Size::new(max_w, max_h)),
        Stretch::new(sh, sv),
    )
}

// ─── StackLayout ────────────────────────────────────────────────────────────

#[test]
fn stack_equal_stretch_equal_split() {
    let mut layout = StackLayout::new(Orientation::Horizontal, 0, glyph(), style());
    let hints = [hint(0, 0, 10, 10, 1, 1), hint(0, 0, 10, 10, 1, 1)];
    let result = layout.compute(Size::new(100, 50), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].size().w(), 50);
    assert_eq!(slots[1].size().w(), 50);
    assert_eq!(slots[0].origin().x(), 0);
    assert_eq!(slots[1].origin().x(), 50);
}

#[test]
fn stack_different_stretch_proportional() {
    let mut layout = StackLayout::new(Orientation::Horizontal, 0, glyph(), style());
    let hints = [
        hint(0, 0, 10, 10, 1, 1),
        hint(0, 0, 10, 10, 2, 1),
        hint(0, 0, 10, 10, 1, 1),
    ];
    let result = layout.compute(Size::new(80, 20), &hints);
    let slots = result.slots();
    // stretch weights 1:2:1, total=4, surplus=80
    assert_eq!(slots[0].size().w(), 20);
    assert_eq!(slots[1].size().w(), 40);
    assert_eq!(slots[2].size().w(), 20);
}

#[test]
fn stack_zero_stretch_gets_min() {
    let mut layout = StackLayout::new(Orientation::Horizontal, 0, glyph(), style());
    let hints = [hint(10, 5, 10, 5, 0, 0), hint(5, 5, 20, 10, 1, 1)];
    let result = layout.compute(Size::new(100, 20), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].size().w(), 10);
    assert_eq!(slots[1].size().w(), 90);
}

#[test]
fn stack_max_capped_surplus_redistributed() {
    let mut layout = StackLayout::new(Orientation::Horizontal, 0, glyph(), style());
    let hints = [hint_max(10, 5, 10, 5, 30, 100, 1, 1), hint(10, 5, 10, 5, 1, 1)];
    // available=100, total_min=20, surplus=80, each gets 40 extra
    // but first is capped at max=30, so gets 20 extra (30 total)
    // remaining 60 goes to second
    let result = layout.compute(Size::new(100, 20), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].size().w(), 30);
    assert_eq!(slots[1].size().w(), 70);
}

#[test]
fn stack_surplus_after_all_maxed_last_stretchable_gets_remainder() {
    let mut layout = StackLayout::new(Orientation::Horizontal, 0, glyph(), style());
    let hints = [
        hint_max(10, 5, 10, 5, 30, 100, 1, 1),
        hint(10, 5, 10, 5, 1, 1),
        hint_max(10, 5, 10, 5, 25, 100, 1, 1),
    ];
    // available=100, total_min=30, surplus=70
    // weights 1:1:1, each gets ~23.3 extra
    // first: min10+23=33 but max=30 → add 20, leftover 3
    // second: min10+23=33, no max → gets 23+leftover from redistribution
    // third: min10+23=33 but max=25 → add 15
    let result = layout.compute(Size::new(100, 20), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].size().w(), 30); // capped
    assert_eq!(slots[2].size().w(), 25); // capped
                                         // remainder goes to second (last stretchable without max)
    assert_eq!(slots[1].size().w(), 45);
}

#[test]
fn stack_container_smaller_than_total_min_proportional_shrink() {
    let mut layout = StackLayout::new(Orientation::Horizontal, 0, glyph(), style());
    let hints = [hint(40, 5, 40, 5, 1, 1), hint(60, 5, 60, 5, 1, 1)];
    // total_min=100, available=50 → proportional shrink
    let result = layout.compute(Size::new(50, 20), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].size().w(), 20);
    assert_eq!(slots[1].size().w(), 30);
}

#[test]
fn stack_gap_produces_line_segments() {
    let mut layout = StackLayout::new(Orientation::Horizontal, 1, glyph(), style());
    let hints = [hint(0, 0, 10, 10, 1, 1), hint(0, 0, 10, 10, 1, 1)];
    // available = 100 - 1 gap = 99, split 49/50 or similar
    let result = layout.compute(Size::new(100, 20), &hints);
    let lines = result.lines();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].orientation(), Orientation::Vertical);
    assert_eq!(lines[0].start(), 0);
    assert_eq!(lines[0].end(), 20);
}

#[test]
fn stack_separator_at_returns_correct_positions() {
    let mut layout = StackLayout::new(Orientation::Horizontal, 1, glyph(), style());
    let hints = [
        hint(10, 5, 10, 5, 1, 1),
        hint(10, 5, 10, 5, 1, 1),
        hint(10, 5, 10, 5, 1, 1),
    ];
    layout.compute(Size::new(62, 20), &hints);
    // available = 62 - 2 gaps = 60, each child gets 20
    // positions: [0, 21, 42]
    // separator_at(0) = positions[1] - gap = 21 - 1 = 20
    assert_eq!(layout.separator_at(0), Some(20));
    assert_eq!(layout.separator_at(1), Some(41));
    assert_eq!(layout.separator_at(2), None);
}

#[test]
fn stack_vertical_orientation() {
    let mut layout = StackLayout::new(Orientation::Vertical, 0, glyph(), style());
    let hints = [hint(5, 0, 5, 10, 1, 1), hint(5, 0, 5, 10, 1, 1)];
    let result = layout.compute(Size::new(80, 40), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].size().h(), 20);
    assert_eq!(slots[1].size().h(), 20);
    assert_eq!(slots[0].size().w(), 80);
    assert_eq!(slots[0].origin().y(), 0);
    assert_eq!(slots[1].origin().y(), 20);
}

// ─── PackLayout ─────────────────────────────────────────────────────────────

#[test]
fn pack_left_fill() {
    let mut layout = PackLayout::new(vec![PackSide::Left, PackSide::Fill], glyph(), style());
    let hints = [hint(5, 5, 20, 10, 1, 1), hint(5, 5, 50, 10, 1, 1)];
    let result = layout.compute(Size::new(100, 40), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].origin().x(), 0);
    assert_eq!(slots[0].size().w(), 20);
    assert_eq!(slots[1].origin().x(), 20);
    assert_eq!(slots[1].size().w(), 80);
}

#[test]
fn pack_top_bottom_fill() {
    let mut layout = PackLayout::new(vec![PackSide::Top, PackSide::Bottom, PackSide::Fill], glyph(), style());
    let hints = [
        hint(5, 5, 50, 10, 1, 1),
        hint(5, 5, 50, 5, 1, 1),
        hint(5, 5, 50, 50, 1, 1),
    ];
    let result = layout.compute(Size::new(80, 40), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].origin().y(), 0);
    assert_eq!(slots[0].size().h(), 10);
    assert_eq!(slots[1].origin().y(), 35); // 40 - 5
    assert_eq!(slots[1].size().h(), 5);
    assert_eq!(slots[2].origin().y(), 10);
    assert_eq!(slots[2].size().h(), 25); // 40 - 10 - 5
}

#[test]
fn pack_right_peels_from_right() {
    let mut layout = PackLayout::new(vec![PackSide::Right, PackSide::Fill], glyph(), style());
    let hints = [hint(5, 5, 30, 10, 1, 1), hint(5, 5, 50, 10, 1, 1)];
    let result = layout.compute(Size::new(100, 40), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].origin().x(), 70);
    assert_eq!(slots[0].size().w(), 30);
    assert_eq!(slots[1].origin().x(), 0);
    assert_eq!(slots[1].size().w(), 70);
}

#[test]
fn pack_multiple_lefts_stack() {
    let mut layout = PackLayout::new(vec![PackSide::Left, PackSide::Left, PackSide::Fill], glyph(), style());
    let hints = [
        hint(5, 5, 20, 10, 1, 1),
        hint(5, 5, 15, 10, 1, 1),
        hint(5, 5, 50, 10, 1, 1),
    ];
    let result = layout.compute(Size::new(100, 40), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].origin().x(), 0);
    assert_eq!(slots[0].size().w(), 20);
    assert_eq!(slots[1].origin().x(), 20);
    assert_eq!(slots[1].size().w(), 15);
    assert_eq!(slots[2].origin().x(), 35);
    assert_eq!(slots[2].size().w(), 65);
}

#[test]
fn pack_fill_takes_all_remaining() {
    let mut layout = PackLayout::new(vec![PackSide::Fill], glyph(), style());
    let hints = [hint(5, 5, 50, 50, 1, 1)];
    let result = layout.compute(Size::new(100, 40), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].origin().x(), 0);
    assert_eq!(slots[0].origin().y(), 0);
    assert_eq!(slots[0].size().w(), 100);
    assert_eq!(slots[0].size().h(), 40);
}

#[test]
fn pack_line_segments_at_boundaries() {
    let mut layout = PackLayout::new(vec![PackSide::Left, PackSide::Top, PackSide::Fill], glyph(), style());
    let hints = [
        hint(5, 5, 20, 10, 1, 1),
        hint(5, 5, 50, 8, 1, 1),
        hint(5, 5, 50, 50, 1, 1),
    ];
    let result = layout.compute(Size::new(100, 40), &hints);
    let lines = result.lines();
    // Left peel → vertical line, Top peel → horizontal line, Fill → no line
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].orientation(), Orientation::Vertical);
    assert_eq!(lines[0].pos(), 20);
    assert_eq!(lines[1].orientation(), Orientation::Horizontal);
}

// ─── FixedLayout ────────────────────────────────────────────────────────────

#[test]
fn fixed_children_at_specified_origins() {
    let mut layout = FixedLayout::new(vec![Point::new(5, 10), Point::new(30, 20)]);
    let hints = [hint(5, 5, 20, 10, 1, 1), hint(5, 5, 15, 8, 1, 1)];
    let result = layout.compute(Size::new(100, 100), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].origin(), Point::new(5, 10));
    assert_eq!(slots[0].size(), Size::new(20, 10));
    assert_eq!(slots[1].origin(), Point::new(30, 20));
    assert_eq!(slots[1].size(), Size::new(15, 8));
}

#[test]
fn fixed_no_line_segments() {
    let mut layout = FixedLayout::new(vec![Point::new(0, 0)]);
    let hints = [hint(5, 5, 20, 10, 1, 1)];
    let result = layout.compute(Size::new(100, 100), &hints);
    assert!(result.lines().is_empty());
}

#[test]
fn fixed_fewer_origins_than_children() {
    let mut layout = FixedLayout::new(vec![Point::new(10, 10)]);
    let hints = [hint(5, 5, 20, 10, 1, 1), hint(5, 5, 15, 8, 1, 1)];
    let result = layout.compute(Size::new(100, 100), &hints);
    let slots = result.slots();
    assert_eq!(slots[0].origin(), Point::new(10, 10));
    assert_eq!(slots[1].origin(), Point::new(0, 0));
    assert_eq!(slots[1].size(), Size::new(15, 8));
}
