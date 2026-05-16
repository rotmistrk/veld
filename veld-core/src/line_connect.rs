//! Line connector helpers — bitmask logic for smart line intersections.

use crate::style::LineChars;

pub(crate) const UP: u8 = 1;
pub(crate) const DOWN: u8 = 2;
pub(crate) const LEFT: u8 = 4;
pub(crate) const RIGHT: u8 = 8;

/// Map a char back to its connection bitmask for a given LineChars set.
pub(crate) fn char_to_bits(ch: char, lc: &LineChars) -> u8 {
    if ch == lc.h() {
        LEFT | RIGHT
    } else if ch == lc.v() {
        UP | DOWN
    } else if ch == lc.tl() {
        RIGHT | DOWN
    } else if ch == lc.tr() {
        LEFT | DOWN
    } else if ch == lc.bl() {
        RIGHT | UP
    } else if ch == lc.br() {
        LEFT | UP
    } else if ch == lc.t_down() {
        LEFT | RIGHT | DOWN
    } else if ch == lc.t_up() {
        LEFT | RIGHT | UP
    } else if ch == lc.t_right() {
        UP | DOWN | RIGHT
    } else if ch == lc.t_left() {
        UP | DOWN | LEFT
    } else if ch == lc.cross() {
        UP | DOWN | LEFT | RIGHT
    } else {
        0
    }
}

/// Map a connection bitmask to the appropriate line char.
pub(crate) fn bits_to_char(bits: u8, lc: &LineChars) -> char {
    match bits {
        b if b == LEFT | RIGHT => lc.h(),
        b if b == UP | DOWN => lc.v(),
        b if b == RIGHT | DOWN => lc.tl(),
        b if b == LEFT | DOWN => lc.tr(),
        b if b == RIGHT | UP => lc.bl(),
        b if b == LEFT | UP => lc.br(),
        b if b == LEFT | RIGHT | DOWN => lc.t_down(),
        b if b == LEFT | RIGHT | UP => lc.t_up(),
        b if b == UP | DOWN | RIGHT => lc.t_right(),
        b if b == UP | DOWN | LEFT => lc.t_left(),
        b if b == UP | DOWN | LEFT | RIGHT => lc.cross(),
        _ => lc.h(),
    }
}
