//! Tests for wide-char edge cases (Rule 15).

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

/// Case 1: Wide char at right edge of buffer → replaced with space.
#[test]
fn wide_char_at_right_edge_becomes_space() {
    let mut buf = make_buf(5, 1);
    buf.put_char(Point::new(4, 0), '你');
    let cells = buf.cells();
    assert_eq!(cells[4].ch(), ' ');
    assert_eq!(cells[4].width(), 1);
}

/// Case 2: Wide char straddling blit boundary (primary visible, continuation clipped).
#[test]
fn wide_char_straddling_blit_boundary() {
    let mut parent = make_buf(3, 1);
    let mut child = make_buf(4, 1);
    child.put_char(Point::new(2, 0), '你');

    parent.blit(&child, Point::new(0, 0));
    let cells = parent.cells();
    assert_eq!(cells[2].ch(), ' ');
    assert_eq!(cells[2].width(), 1);
}

/// Case 3: Overlapping blit overwrites only continuation cell → primary also cleared.
#[test]
fn overwrite_continuation_clears_primary() {
    let mut parent = make_buf(10, 1);
    parent.put_char(Point::new(3, 0), '你');

    let mut child = make_buf(1, 1);
    child.put_char(Point::new(0, 0), 'X');
    parent.blit(&child, Point::new(4, 0));

    let cells = parent.cells();
    assert_eq!(cells[3].ch(), ' ');
    assert_eq!(cells[3].width(), 1);
    assert_eq!(cells[4].ch(), 'X');
}

/// Case 4: Overlapping blit overwrites only primary cell → continuation also cleared.
#[test]
fn overwrite_primary_clears_continuation() {
    let mut parent = make_buf(10, 1);
    parent.put_char(Point::new(3, 0), '你');

    let mut child = make_buf(1, 1);
    child.put_char(Point::new(0, 0), 'Y');
    parent.blit(&child, Point::new(3, 0));

    let cells = parent.cells();
    assert_eq!(cells[3].ch(), 'Y');
    assert_eq!(cells[3].width(), 1);
    assert_eq!(cells[4].ch(), ' ');
    assert_eq!(cells[4].width(), 1);
}

/// Case 5: Wide char at col 0 of child blitted at odd parent offset.
#[test]
fn wide_char_col0_odd_offset_no_trace() {
    let mut parent = make_buf(10, 1);
    parent.fill_rect(0, 0, 10, 1, '.');

    let mut child = make_buf(4, 1);
    child.put_char(Point::new(0, 0), '世');
    child.put_char(Point::new(2, 0), 'A');

    parent.blit(&child, Point::new(3, 0));

    let cells = parent.cells();
    assert_eq!(cells[3].ch(), '世');
    assert_eq!(cells[3].width(), 2);
    assert_eq!(cells[4].width(), 0);
    assert_eq!(cells[5].ch(), 'A');
    assert_eq!(cells[2].ch(), '.');
}

/// Wide char half-hidden (continuation clipped), narrow char adjacent in parent preserved.
#[test]
fn wide_char_half_hidden_followed_by_narrow() {
    let mut parent = make_buf(6, 1);
    parent.put_char(Point::new(3, 0), 'X');

    let mut child = make_buf(3, 1);
    child.put_char(Point::new(2, 0), '你');

    parent.blit(&child, Point::new(0, 0));

    let cells = parent.cells();
    assert_eq!(cells[2].ch(), ' ');
    assert_eq!(cells[2].width(), 1);
    assert_eq!(cells[3].ch(), 'X');
}

/// Parent narrow char overwritten by wide char continuation from blit.
#[test]
fn narrow_char_followed_by_half_hidden_wide() {
    let mut parent = make_buf(6, 1);
    parent.put_char(Point::new(2, 0), 'A');

    let mut child = make_buf(2, 1);
    child.put_char(Point::new(0, 0), '世');

    parent.blit(&child, Point::new(1, 0));

    let cells = parent.cells();
    assert_eq!(cells[1].ch(), '世');
    assert_eq!(cells[1].width(), 2);
    assert_eq!(cells[2].width(), 0);
}

/// Wide char at even col of child, blitted to even parent offset.
#[test]
fn wide_char_at_even_position_blit() {
    let mut parent = make_buf(10, 1);
    parent.fill_rect(0, 0, 10, 1, '.');

    let mut child = make_buf(4, 1);
    child.put_char(Point::new(0, 0), '你');
    child.put_char(Point::new(2, 0), 'B');

    parent.blit(&child, Point::new(2, 0));

    let cells = parent.cells();
    assert_eq!(cells[2].ch(), '你');
    assert_eq!(cells[2].width(), 2);
    assert_eq!(cells[4].ch(), 'B');
    assert_eq!(cells[1].ch(), '.');
}

/// Wide char at odd col of child, blitted to odd parent offset.
#[test]
fn wide_char_at_odd_position_blit() {
    let mut parent = make_buf(10, 1);
    parent.fill_rect(0, 0, 10, 1, '.');

    let mut child = make_buf(4, 1);
    child.put_char(Point::new(1, 0), '世');
    child.put_char(Point::new(3, 0), 'C');

    parent.blit(&child, Point::new(3, 0));

    let cells = parent.cells();
    assert_eq!(cells[4].ch(), '世');
    assert_eq!(cells[4].width(), 2);
    assert_eq!(cells[6].ch(), 'C');
    assert_eq!(cells[2].ch(), '.');
}

/// Wide char's continuation overlapped by a border line (vline).
#[test]
fn wide_char_continuation_overlapped_by_border() {
    let mut buf = make_buf(10, 1);
    buf.put_char(Point::new(3, 0), '你');

    buf.vline(4, 0, 0, GlyphId::BORDER_WINDOW);

    let cells = buf.cells();
    assert_eq!(cells[3].ch(), ' ');
    assert_eq!(cells[3].width(), 1);
    assert_eq!(cells[4].ch(), '│');
}

/// Wide char's primary overlapped by a border line (vline).
#[test]
fn wide_char_primary_overlapped_by_border() {
    let mut buf = make_buf(10, 1);
    buf.put_char(Point::new(5, 0), '世');

    buf.vline(5, 0, 0, GlyphId::BORDER_WINDOW);

    let cells = buf.cells();
    assert_eq!(cells[5].ch(), '│');
    assert_eq!(cells[5].width(), 1);
    assert_eq!(cells[6].ch(), ' ');
    assert_eq!(cells[6].width(), 1);
}

/// Wide char right half clipped by blit region boundary.
#[test]
fn wide_char_right_half_clipped_by_blit_region() {
    let mut parent = make_buf(10, 1);
    parent.fill_rect(0, 0, 10, 1, '.');

    let mut child = make_buf(6, 1);
    child.put_char(Point::new(4, 0), '世');

    // Blit at col 5 → src_w = min(6, 10-5) = 5, only cols 0..4 blitted
    // Col 4 is primary but col+1=5 >= src_w=5 → space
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
