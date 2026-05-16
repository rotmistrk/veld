use crate::style::{Attrs, Color, GlyphId, ResolvedStyle, StyleId};

#[test]
fn attrs_bold_italic() {
    let a = Attrs::new().with_bold().with_italic();
    assert!(a.bold());
    assert!(a.italic());
    assert!(!a.dim());
    assert!(!a.underline());
    assert!(!a.reverse());
    assert!(!a.strikethrough());
}

#[test]
fn attrs_all_builders() {
    let a = Attrs::new()
        .with_bold()
        .with_dim()
        .with_italic()
        .with_underline()
        .with_reverse()
        .with_strikethrough();
    assert!(a.bold());
    assert!(a.dim());
    assert!(a.italic());
    assert!(a.underline());
    assert!(a.reverse());
    assert!(a.strikethrough());
}

#[test]
fn attrs_default_all_false() {
    let a = Attrs::new();
    assert!(!a.bold());
    assert!(!a.dim());
    assert!(!a.italic());
    assert!(!a.underline());
    assert!(!a.reverse());
    assert!(!a.strikethrough());
}

#[test]
fn resolved_style_construction() {
    let fg = Color::Rgb(255, 0, 0);
    let bg = Color::Ansi(4);
    let attrs = Attrs::new().with_bold();
    let s = ResolvedStyle::new(fg, bg, attrs);
    assert_eq!(s.fg(), fg);
    assert_eq!(s.bg(), bg);
    assert_eq!(s.attrs(), attrs);
}

#[test]
fn resolved_style_default() {
    let s = ResolvedStyle::default();
    assert_eq!(s.fg(), Color::Reset);
    assert_eq!(s.bg(), Color::Reset);
    assert_eq!(s.attrs(), Attrs::new());
}

#[test]
fn color_variants() {
    let _ = Color::Reset;
    let _ = Color::Transparent;
    let c = Color::Ansi(42);
    assert_eq!(c, Color::Ansi(42));
    let c2 = Color::Rgb(10, 20, 30);
    assert_eq!(c2, Color::Rgb(10, 20, 30));
}

#[test]
fn color_default_is_reset() {
    assert_eq!(Color::default(), Color::Reset);
}

#[test]
fn style_id_default() {
    assert_eq!(StyleId::DEFAULT.0, 0);
    assert_eq!(StyleId::BORDER.0, 1);
    assert_eq!(StyleId::BORDER_FOCUSED.0, 2);
    assert_eq!(StyleId::SELECTION.0, 3);
    assert_eq!(StyleId::SCROLLBAR.0, 4);
    assert_eq!(StyleId::SCROLLBAR_THUMB.0, 5);
}

#[test]
fn glyph_id_constants() {
    assert_eq!(GlyphId::BORDER_WINDOW.0, 0);
    assert_eq!(GlyphId::BORDER_DIALOG.0, 1);
    assert_eq!(GlyphId::ELLIPSIS.0, 15);
    assert_eq!(GlyphId::ARROW_RIGHT.0, 13);
    assert_eq!(GlyphId::PROGRESS.0, 14);
}
