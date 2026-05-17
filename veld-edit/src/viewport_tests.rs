//! Tests for wrap-aware Viewport.

use crate::buffer::TextBuffer;
use crate::viewport::Viewport;
use crate::wrap::CharWrapLayout;

fn make_layout(width: u16, text: &str) -> CharWrapLayout {
    let buf = TextBuffer::from_text(text);
    let mut layout = CharWrapLayout::new(width);
    layout.rebuild(&buf);
    layout
}

#[test]
fn ensure_visible_no_scroll_needed() {
    let layout = make_layout(80, "line1\nline2\nline3");
    let mut vp = Viewport::new(80, 10);
    vp.ensure_cursor_visible(1, 0, &layout);
    assert_eq!(vp.scroll_line(), 0);
}

#[test]
fn ensure_visible_scrolls_down() {
    let layout = make_layout(80, "a\nb\nc\nd\ne\nf");
    let mut vp = Viewport::new(80, 3);
    vp.ensure_cursor_visible(4, 0, &layout);
    assert_eq!(vp.scroll_line(), 2);
}

#[test]
fn ensure_visible_with_wrap() {
    // Width 5: "abcdefghij" (10 chars) wraps to 2 physical rows
    let layout = make_layout(5, "abcdefghij\nshort\nx");
    let mut vp = Viewport::new(5, 3);
    // Line 0 takes 2 rows, line 1 takes 1 row = 3 rows total for lines 0-1
    // Cursor on line 2 should require scrolling
    vp.ensure_cursor_visible(2, 0, &layout);
    assert!(vp.scroll_line() >= 1);
}

#[test]
fn visible_line_range_with_wrap() {
    // Width 5: "abcdefghij" wraps to 2 rows
    let layout = make_layout(5, "abcdefghij\nshort\nx\ny\nz");
    let vp = Viewport::new(5, 3);
    // From scroll_line 0: line 0 takes 2 rows, line 1 takes 1 row = 3 rows
    let (first, last) = vp.visible_line_range(&layout);
    assert_eq!(first, 0);
    assert_eq!(last, 1);
}
