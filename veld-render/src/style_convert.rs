//! Veld style → crossterm style conversion.

use crossterm::style::{self, Attribute};
use veld_core::style::{Attrs, Color};

/// Convert veld Color to crossterm Color.
pub(crate) fn to_ct_color(c: Color) -> style::Color {
    match c {
        Color::Reset | Color::Transparent => style::Color::Reset,
        Color::Ansi(n) => style::Color::AnsiValue(n),
        Color::Rgb(r, g, b) => style::Color::Rgb { r, g, b },
    }
}

/// Collect crossterm Attributes from veld Attrs.
pub(crate) fn to_ct_attributes(attrs: Attrs) -> style::Attributes {
    let mut out = style::Attributes::default();
    if attrs.bold() {
        out.set(Attribute::Bold);
    }
    if attrs.dim() {
        out.set(Attribute::Dim);
    }
    if attrs.italic() {
        out.set(Attribute::Italic);
    }
    if attrs.underline() {
        out.set(Attribute::Underlined);
    }
    if attrs.reverse() {
        out.set(Attribute::Reverse);
    }
    if attrs.strikethrough() {
        out.set(Attribute::CrossedOut);
    }
    out
}
