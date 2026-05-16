use crate::geometry::{rect_subtract, Rect};
use crate::region::Region;

#[test]
fn new_non_empty_rect() {
    let r = Region::new(Rect::new(0, 0, 10, 10));
    assert_eq!(r.rects().len(), 1);
    assert_eq!(r.rects()[0], Rect::new(0, 0, 10, 10));
}

#[test]
fn new_empty_rect() {
    let r = Region::new(Rect::new(0, 0, 0, 5));
    assert!(r.is_empty());
    assert_eq!(r.rects().len(), 0);
}

#[test]
fn subtract_partial_creates_fragments() {
    let mut r = Region::new(Rect::new(0, 0, 10, 10));
    r.subtract(Rect::new(3, 3, 4, 4));
    assert!(r.rects().len() > 1);
    assert!(!r.is_empty());
}

#[test]
fn subtract_non_overlapping_unchanged() {
    let mut r = Region::new(Rect::new(0, 0, 5, 5));
    r.subtract(Rect::new(10, 10, 5, 5));
    assert_eq!(r.rects().len(), 1);
    assert_eq!(r.rects()[0], Rect::new(0, 0, 5, 5));
}

#[test]
fn subtract_full_cover_empty() {
    let mut r = Region::new(Rect::new(2, 2, 3, 3));
    r.subtract(Rect::new(0, 0, 10, 10));
    assert!(r.is_empty());
}

#[test]
fn clip_to_smaller_boundary() {
    let mut r = Region::new(Rect::new(0, 0, 10, 10));
    r.clip(Rect::new(2, 2, 4, 4));
    assert_eq!(r.rects().len(), 1);
    assert_eq!(r.rects()[0], Rect::new(2, 2, 4, 4));
}

#[test]
fn clip_non_overlapping_empty() {
    let mut r = Region::new(Rect::new(0, 0, 5, 5));
    r.clip(Rect::new(10, 10, 5, 5));
    assert!(r.is_empty());
}

#[test]
fn is_empty_on_default() {
    let r = Region::default();
    assert!(r.is_empty());
}

#[test]
fn is_empty_false_on_non_empty() {
    let r = Region::new(Rect::new(0, 0, 1, 1));
    assert!(!r.is_empty());
}

#[test]
fn rects_accessor() {
    let r = Region::new(Rect::new(1, 2, 3, 4));
    let rects = r.rects();
    assert_eq!(rects.len(), 1);
    assert_eq!(rects[0].x(), 1);
    assert_eq!(rects[0].y(), 2);
    assert_eq!(rects[0].w(), 3);
    assert_eq!(rects[0].h(), 4);
}

// --- rect_subtract tests ---

#[test]
fn rect_subtract_non_overlapping() {
    let result = rect_subtract(Rect::new(0, 0, 5, 5), Rect::new(10, 10, 5, 5));
    assert_eq!(result.len(), 1);
    assert_eq!(result[0], Rect::new(0, 0, 5, 5));
}

#[test]
fn rect_subtract_partial_overlap() {
    let result = rect_subtract(Rect::new(0, 0, 10, 10), Rect::new(3, 3, 4, 4));
    // Up to 4 fragments: top, bottom, left, right
    assert_eq!(result.len(), 4);
    let total_area: u32 = result.iter().map(|r| r.w() as u32 * r.h() as u32).sum();
    // Original 100 minus intersection 16 = 84
    assert_eq!(total_area, 84);
}

#[test]
fn rect_subtract_full_cover() {
    let result = rect_subtract(Rect::new(2, 2, 3, 3), Rect::new(0, 0, 10, 10));
    assert!(result.is_empty());
}

#[test]
fn rect_subtract_edge_overlap_top() {
    // Occluder covers top strip only
    let result = rect_subtract(Rect::new(0, 0, 10, 10), Rect::new(0, 0, 10, 3));
    // Should leave bottom portion
    assert!(!result.is_empty());
    let total_area: u32 = result.iter().map(|r| r.w() as u32 * r.h() as u32).sum();
    assert_eq!(total_area, 70); // 10*10 - 10*3
}

#[test]
fn rect_subtract_edge_overlap_left() {
    let result = rect_subtract(Rect::new(0, 0, 10, 10), Rect::new(0, 0, 3, 10));
    let total_area: u32 = result.iter().map(|r| r.w() as u32 * r.h() as u32).sum();
    assert_eq!(total_area, 70); // 10*10 - 3*10
}
