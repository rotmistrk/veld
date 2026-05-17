use super::traits::WrapLayout;
use super::{CharWrapLayout, NoWrapLayout, WordWrapLayout};
use crate::buffer::TextBuffer;

#[test]
fn no_wrap_identity() {
    let layout = NoWrapLayout::new(5);
    assert_eq!(layout.logical_to_physical(3, 7), (3, 7));
    assert_eq!(layout.physical_to_logical(3, 7), (3, 7));
    assert_eq!(layout.total_physical_rows(), 5);
    assert_eq!(layout.first_row_of_line(2), 2);
    assert_eq!(layout.physical_rows(0), 1);
}

#[test]
fn char_wrap_short_line() {
    let buf = TextBuffer::from_text("hi");
    let mut layout = CharWrapLayout::new(80);
    layout.rebuild(&buf);
    assert_eq!(layout.physical_rows(0), 1);
}

#[test]
fn char_wrap_exact_width() {
    // Line of exactly 80 chars = 1 physical row
    let line = "a".repeat(80);
    let buf = TextBuffer::from_text(&line);
    let mut layout = CharWrapLayout::new(80);
    layout.rebuild(&buf);
    assert_eq!(layout.physical_rows(0), 1);
}

#[test]
fn char_wrap_double_width() {
    // Line of 160 chars with width 80 = 2 physical rows
    let line = "b".repeat(160);
    let buf = TextBuffer::from_text(&line);
    let mut layout = CharWrapLayout::new(80);
    layout.rebuild(&buf);
    assert_eq!(layout.physical_rows(0), 2);
}

#[test]
fn char_wrap_logical_to_physical() {
    // col 85 with width 80 → row 1, col 5
    let line = "c".repeat(160);
    let buf = TextBuffer::from_text(&line);
    let mut layout = CharWrapLayout::new(80);
    layout.rebuild(&buf);
    assert_eq!(layout.logical_to_physical(0, 85), (1, 5));
}

#[test]
fn char_wrap_physical_to_logical() {
    // row 1, col 5 with width 80 → line 0, col 85
    let line = "d".repeat(160);
    let buf = TextBuffer::from_text(&line);
    let mut layout = CharWrapLayout::new(80);
    layout.rebuild(&buf);
    assert_eq!(layout.physical_to_logical(1, 5), (0, 85));
}

#[test]
fn char_wrap_total_rows() {
    // Line 0: 160 chars → 2 rows, Line 1: 40 chars → 1 row, Line 2: 5 chars → 1 row
    let text = format!("{}\n{}\n{}", "e".repeat(160), "f".repeat(40), "g".repeat(5));
    let buf = TextBuffer::from_text(&text);
    let mut layout = CharWrapLayout::new(80);
    layout.rebuild(&buf);
    assert_eq!(layout.total_physical_rows(), 4); // 2 + 1 + 1
}

#[test]
fn word_wrap_breaks_at_space() {
    // "hello world foo" at width 10 should break after "hello " (at col 6)
    let buf = TextBuffer::from_text("hello world foo");
    let mut layout = WordWrapLayout::new(10);
    layout.rebuild(&buf);
    // "hello " fits in 10, "world foo" remains
    // Actually: "hello worl" would be 10 chars, break at last space before col 10
    // "hello " ends at col 6, that's the last break point before col 10
    assert_eq!(layout.physical_rows(0), 2);
    // First segment: "hello " (cols 0..6), second: "world foo" (cols 6..15)
    assert_eq!(layout.logical_to_physical(0, 0), (0, 0));
    assert_eq!(layout.logical_to_physical(0, 6), (1, 0));
}

#[test]
fn word_wrap_long_word_fallback() {
    // "abcdefghijklmnop" (16 chars) at width 10 — no spaces, falls back to char wrap
    let buf = TextBuffer::from_text("abcdefghijklmnop");
    let mut layout = WordWrapLayout::new(10);
    layout.rebuild(&buf);
    assert_eq!(layout.physical_rows(0), 2); // 10 + 6
    assert_eq!(layout.logical_to_physical(0, 10), (1, 0));
}

#[test]
fn word_wrap_logical_to_physical() {
    let buf = TextBuffer::from_text("the quick brown fox");
    let mut layout = WordWrapLayout::new(10);
    layout.rebuild(&buf);
    // "the quick " = 10 chars, break at col 10
    // "brown fox" = 9 chars, fits
    assert_eq!(layout.physical_rows(0), 2);
    assert_eq!(layout.logical_to_physical(0, 10), (1, 0));
    assert_eq!(layout.logical_to_physical(0, 14), (1, 4));
}

#[test]
fn empty_line_one_row() {
    let buf = TextBuffer::from_text("");
    let mut char_layout = CharWrapLayout::new(80);
    char_layout.rebuild(&buf);
    assert_eq!(char_layout.physical_rows(0), 1);

    let mut word_layout = WordWrapLayout::new(80);
    word_layout.rebuild(&buf);
    assert_eq!(word_layout.physical_rows(0), 1);
}
