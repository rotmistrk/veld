use crate::line_connect::{bits_to_char, char_to_bits, DOWN, LEFT, RIGHT, UP};
use crate::style::LineChars;

const LC: LineChars = LineChars::THIN;

#[test]
fn char_to_bits_h() {
    assert_eq!(char_to_bits(LC.h(), &LC), LEFT | RIGHT);
}

#[test]
fn char_to_bits_v() {
    assert_eq!(char_to_bits(LC.v(), &LC), UP | DOWN);
}

#[test]
fn char_to_bits_tl() {
    assert_eq!(char_to_bits(LC.tl(), &LC), RIGHT | DOWN);
}

#[test]
fn char_to_bits_tr() {
    assert_eq!(char_to_bits(LC.tr(), &LC), LEFT | DOWN);
}

#[test]
fn char_to_bits_bl() {
    assert_eq!(char_to_bits(LC.bl(), &LC), RIGHT | UP);
}

#[test]
fn char_to_bits_br() {
    assert_eq!(char_to_bits(LC.br(), &LC), LEFT | UP);
}

#[test]
fn char_to_bits_t_down() {
    assert_eq!(char_to_bits(LC.t_down(), &LC), LEFT | RIGHT | DOWN);
}

#[test]
fn char_to_bits_t_up() {
    assert_eq!(char_to_bits(LC.t_up(), &LC), LEFT | RIGHT | UP);
}

#[test]
fn char_to_bits_t_right() {
    assert_eq!(char_to_bits(LC.t_right(), &LC), UP | DOWN | RIGHT);
}

#[test]
fn char_to_bits_t_left() {
    assert_eq!(char_to_bits(LC.t_left(), &LC), UP | DOWN | LEFT);
}

#[test]
fn char_to_bits_cross() {
    assert_eq!(char_to_bits(LC.cross(), &LC), UP | DOWN | LEFT | RIGHT);
}

#[test]
fn char_to_bits_unknown() {
    assert_eq!(char_to_bits('?', &LC), 0);
}

#[test]
fn bits_to_char_all_valid() {
    assert_eq!(bits_to_char(LEFT | RIGHT, &LC), LC.h());
    assert_eq!(bits_to_char(UP | DOWN, &LC), LC.v());
    assert_eq!(bits_to_char(RIGHT | DOWN, &LC), LC.tl());
    assert_eq!(bits_to_char(LEFT | DOWN, &LC), LC.tr());
    assert_eq!(bits_to_char(RIGHT | UP, &LC), LC.bl());
    assert_eq!(bits_to_char(LEFT | UP, &LC), LC.br());
    assert_eq!(bits_to_char(LEFT | RIGHT | DOWN, &LC), LC.t_down());
    assert_eq!(bits_to_char(LEFT | RIGHT | UP, &LC), LC.t_up());
    assert_eq!(bits_to_char(UP | DOWN | RIGHT, &LC), LC.t_right());
    assert_eq!(bits_to_char(UP | DOWN | LEFT, &LC), LC.t_left());
    assert_eq!(bits_to_char(UP | DOWN | LEFT | RIGHT, &LC), LC.cross());
}

#[test]
fn bits_to_char_invalid_fallback() {
    // Invalid bitmask falls back to h()
    assert_eq!(bits_to_char(0, &LC), LC.h());
    assert_eq!(bits_to_char(UP, &LC), LC.h()); // single direction
}

#[test]
fn round_trip_all_chars() {
    let chars = [
        LC.h(),
        LC.v(),
        LC.tl(),
        LC.tr(),
        LC.bl(),
        LC.br(),
        LC.t_down(),
        LC.t_up(),
        LC.t_right(),
        LC.t_left(),
        LC.cross(),
    ];
    for ch in chars {
        let bits = char_to_bits(ch, &LC);
        assert_ne!(bits, 0, "char {ch} should have non-zero bits");
        assert_eq!(bits_to_char(bits, &LC), ch, "round-trip failed for {ch}");
    }
}
