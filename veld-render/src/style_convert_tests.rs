//! Tests for veld style → crossterm style conversion.

use crossterm::style::{self, Attribute};
use veld_core::style::{Attrs, Color};

use crate::style_convert::{to_ct_attributes, to_ct_color};

#[test]
fn color_reset() {
    assert_eq!(to_ct_color(Color::Reset), style::Color::Reset);
}

#[test]
fn color_transparent() {
    assert_eq!(to_ct_color(Color::Transparent), style::Color::Reset);
}

#[test]
fn color_ansi() {
    assert_eq!(to_ct_color(Color::Ansi(196)), style::Color::AnsiValue(196));
}

#[test]
fn color_rgb() {
    assert_eq!(
        to_ct_color(Color::Rgb(255, 128, 0)),
        style::Color::Rgb { r: 255, g: 128, b: 0 }
    );
}

#[test]
fn attrs_empty() {
    let attrs = Attrs::new();
    let ct = to_ct_attributes(attrs);
    assert!(!ct.has(Attribute::Bold));
    assert!(!ct.has(Attribute::Italic));
}

#[test]
fn attrs_bold_italic() {
    let attrs = Attrs::new().with_bold().with_italic();
    let ct = to_ct_attributes(attrs);
    assert!(ct.has(Attribute::Bold));
    assert!(ct.has(Attribute::Italic));
    assert!(!ct.has(Attribute::Dim));
}

#[test]
fn attrs_all() {
    let attrs = Attrs::new()
        .with_bold()
        .with_dim()
        .with_italic()
        .with_underline()
        .with_reverse()
        .with_strikethrough();
    let ct = to_ct_attributes(attrs);
    assert!(ct.has(Attribute::Bold));
    assert!(ct.has(Attribute::Dim));
    assert!(ct.has(Attribute::Italic));
    assert!(ct.has(Attribute::Underlined));
    assert!(ct.has(Attribute::Reverse));
    assert!(ct.has(Attribute::CrossedOut));
}

#[test]
fn attrs_single_underline() {
    let attrs = Attrs::new().with_underline();
    let ct = to_ct_attributes(attrs);
    assert!(ct.has(Attribute::Underlined));
    assert!(!ct.has(Attribute::Bold));
}
