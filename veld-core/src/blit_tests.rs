//! Tests for wide-char behavior during blit (overlapping buffers).

use std::sync::Arc;

use crate::buffer::Buffer;
use crate::compositable::Compositable;
use crate::drawable::{Drawable, ViewBuffer};
use crate::geometry::Point;
use crate::style::GlyphId;
use crate::theme::BasicTheme;

fn make_buf(w: u16, h: u16) -> Buffer {
    Buffer::new(w, h, Arc::new(BasicTheme::default()))
}

/// Wide char right half clipped by blit region boundary.
#[test]
fn wide_char_right_half_clipped_by_blit_region() {
    let mut parent = make_buf(10, 1);
    parent.fill_rect(0, 0, 10, 1, '.');

    let mut child = make_buf(6, 1);
    child.put_char(Point::new(4, 0), '世');

    parent.blit(&child, Point::new(5, 0));

    let cells = parent.cells();
    assert_eq!(cells[9].ch(), ' ');
    assert_eq!(cells[9].width(), 1);
}

/// Border blit over wide char continuation in parent.
#[test]
fn border_blit_over_wide_char_continuation() {
    let mut parent = make_buf(20, 3);
    parent.put_char(Point::new(4, 1), '你');
    parent.put_char(Point::new(6, 1), '好');

    let mut child = make_buf(1, 3);
    child.vline(0, 0, 2, GlyphId::BORDER_WINDOW);

    parent.blit(&child, Point::new(5, 0));

    let cells = parent.cells();
    let w = 20usize;
    assert_eq!(cells[1 * w + 4].ch(), ' ', "orphan primary cleared");
    assert_eq!(cells[1 * w + 4].width(), 1);
    assert_eq!(cells[1 * w + 5].ch(), '│', "border char placed");
    assert_eq!(cells[1 * w + 6].ch(), '好');
    assert_eq!(cells[1 * w + 6].width(), 2);
}

/// Border blit over wide char primary in parent.
#[test]
fn border_blit_over_wide_char_primary() {
    let mut parent = make_buf(20, 3);
    parent.put_char(Point::new(5, 1), '世');

    let mut child = make_buf(1, 3);
    child.vline(0, 0, 2, GlyphId::BORDER_WINDOW);

    parent.blit(&child, Point::new(5, 0));

    let cells = parent.cells();
    let w = 20usize;
    assert_eq!(cells[1 * w + 5].ch(), '│', "border overwrote primary");
    assert_eq!(cells[1 * w + 6].ch(), ' ', "ghost continuation cleared");
    assert_eq!(cells[1 * w + 6].width(), 1);
}

/// Wide char in parent, another buffer covers only the right half (continuation).
#[test]
fn wide_char_right_half_covered_by_another_buffer() {
    let mut parent = make_buf(10, 1);
    parent.put_char(Point::new(3, 0), '你');
    parent.put_char(Point::new(5, 0), 'Z');

    let mut child = make_buf(3, 1);
    child.put_char(Point::new(0, 0), 'A');
    child.put_char(Point::new(1, 0), 'B');
    child.put_char(Point::new(2, 0), 'C');

    parent.blit(&child, Point::new(4, 0));

    let cells = parent.cells();
    assert_eq!(cells[3].ch(), ' ', "orphan primary cleared");
    assert_eq!(cells[3].width(), 1);
    assert_eq!(cells[4].ch(), 'A');
    assert_eq!(cells[5].ch(), 'B');
    assert_eq!(cells[6].ch(), 'C');
}

/// Wide char in parent, another buffer covers only the left half (primary).
#[test]
fn wide_char_left_half_covered_by_another_buffer() {
    let mut parent = make_buf(10, 1);
    parent.put_char(Point::new(5, 0), '世');

    let mut child = make_buf(3, 1);
    child.put_char(Point::new(0, 0), 'X');
    child.put_char(Point::new(1, 0), 'Y');
    child.put_char(Point::new(2, 0), 'Z');

    parent.blit(&child, Point::new(4, 0));

    let cells = parent.cells();
    assert_eq!(cells[5].ch(), 'Y');
    assert_eq!(cells[5].width(), 1);
    assert_eq!(cells[6].ch(), 'Z');
    assert_eq!(cells[6].width(), 1);
}

/// Wide char continuation lands exactly at parent's right edge — fits.
#[test]
fn wide_char_continuation_at_parent_right_edge() {
    let mut parent = make_buf(6, 1);
    parent.fill_rect(0, 0, 6, 1, '.');

    let mut child = make_buf(4, 1);
    child.put_char(Point::new(0, 0), '你');

    parent.blit(&child, Point::new(4, 0));

    let cells = parent.cells();
    assert_eq!(cells[4].ch(), '你');
    assert_eq!(cells[4].width(), 2);
    assert_eq!(cells[5].width(), 0);
}

/// Wide char continuation would go beyond parent's right edge — clipped to space.
#[test]
fn wide_char_continuation_beyond_parent_right_edge() {
    let mut parent = make_buf(5, 1);
    parent.fill_rect(0, 0, 5, 1, '.');

    let mut child = make_buf(4, 1);
    child.put_char(Point::new(0, 0), '你');

    // Blit at offset 4: src_w = min(4, 5-4) = 1
    parent.blit(&child, Point::new(4, 0));

    let cells = parent.cells();
    assert_eq!(cells[4].ch(), ' ', "wide char clipped → space");
    assert_eq!(cells[4].width(), 1);
    assert_eq!(cells[3].ch(), '.');
}
