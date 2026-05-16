//! Tests for line connectors and border drawing.

use std::sync::Arc;

use crate::buffer::Buffer;
use crate::compositable::Compositable;
use crate::drawable::Drawable;
use crate::geometry::Point;
use crate::style::GlyphId;
use crate::theme::BasicTheme;

fn make_buf(w: u16, h: u16) -> Buffer {
    Buffer::new(w, h, Arc::new(BasicTheme::default()))
}

/// hline then vline crossing → intersection is cross character.
#[test]
fn hline_vline_intersection_is_cross() {
    let mut buf = make_buf(10, 10);
    buf.hline(5, 0, 9, GlyphId::BORDER_WINDOW);
    buf.vline(4, 0, 9, GlyphId::BORDER_WINDOW);

    let cells = buf.cells();
    let cross_idx = 5 * 10 + 4;
    assert_eq!(cells[cross_idx].ch(), '┼');
}

/// Box with non-overlapping lines has correct structure.
#[test]
fn bordered_box_has_correct_corners() {
    let mut buf = make_buf(10, 5);
    let g = GlyphId::BORDER_WINDOW;
    buf.hline(0, 1, 8, g);
    buf.hline(4, 1, 8, g);
    buf.vline(0, 0, 4, g);
    buf.vline(9, 0, 4, g);

    let cells = buf.cells();
    assert_eq!(cells[0].ch(), '│', "left-top is just vline");
    assert_eq!(cells[1].ch(), '─', "top row is hline");
}

/// Two overlapping boxes — border intersections produce ┼.
#[test]
fn overlapping_borders_produce_connectors() {
    let g = GlyphId::BORDER_WINDOW;
    let mut buf = make_buf(20, 10);

    buf.hline(0, 0, 9, g);
    buf.hline(4, 0, 9, g);
    buf.vline(0, 0, 4, g);
    buf.vline(9, 0, 4, g);

    buf.hline(2, 5, 14, g);
    buf.hline(6, 5, 14, g);
    buf.vline(5, 2, 6, g);
    buf.vline(14, 2, 6, g);

    let cells = buf.cells();
    let w = 20usize;
    assert_eq!(cells[2 * w + 9].ch(), '┼');
    assert_eq!(cells[2 * w + 5].ch(), '┼');
    assert_eq!(cells[4 * w + 9].ch(), '┼');
    assert_eq!(cells[4 * w + 5].ch(), '┼');
}

/// Horizontal divider with explicit ├/┤ junctions.
#[test]
fn divider_line_produces_t_pieces() {
    let g = GlyphId::BORDER_WINDOW;
    let mut buf = make_buf(10, 5);

    buf.hline(0, 1, 8, g);
    buf.hline(4, 1, 8, g);
    buf.vline(0, 1, 3, g);
    buf.vline(9, 1, 3, g);
    buf.put_char(Point::new(0, 0), '┌');
    buf.put_char(Point::new(9, 0), '┐');
    buf.put_char(Point::new(0, 4), '└');
    buf.put_char(Point::new(9, 4), '┘');

    buf.hline(2, 1, 8, g);
    buf.put_char(Point::new(0, 2), '├');
    buf.put_char(Point::new(9, 2), '┤');

    let cells = buf.cells();
    let w = 10usize;
    assert_eq!(cells[2 * w + 0].ch(), '├');
    assert_eq!(cells[2 * w + 9].ch(), '┤');
    assert_eq!(cells[2 * w + 5].ch(), '─');
}

/// Vertical divider with explicit ┬/┴ junctions.
#[test]
fn vertical_divider_produces_t_pieces() {
    let g = GlyphId::BORDER_WINDOW;
    let mut buf = make_buf(10, 5);

    buf.hline(0, 1, 8, g);
    buf.hline(4, 1, 8, g);
    buf.vline(0, 1, 3, g);
    buf.vline(9, 1, 3, g);
    buf.put_char(Point::new(0, 0), '┌');
    buf.put_char(Point::new(9, 0), '┐');
    buf.put_char(Point::new(0, 4), '└');
    buf.put_char(Point::new(9, 4), '┘');

    buf.vline(5, 1, 3, g);
    buf.put_char(Point::new(5, 0), '┬');
    buf.put_char(Point::new(5, 4), '┴');

    let cells = buf.cells();
    let w = 10usize;
    assert_eq!(cells[0 * w + 5].ch(), '┬');
    assert_eq!(cells[4 * w + 5].ch(), '┴');
    assert_eq!(cells[2 * w + 5].ch(), '│');
}
