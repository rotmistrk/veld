use crate::style::{Attrs, Color, Glyph, GlyphId, ResolvedStyle, StyleId};
use crate::theme::{BasicTheme, GlyphSet, Palette, Theme};

// --- Palette tests ---

#[test]
fn palette_set_and_resolve() {
    let mut p = Palette::new();
    let style = ResolvedStyle::new(Color::Rgb(1, 2, 3), Color::Reset, Attrs::new());
    p.set(StyleId::BORDER, style);
    assert_eq!(p.resolve(StyleId::BORDER), style);
}

#[test]
fn palette_register_returns_new_id() {
    let mut p = Palette::new();
    let style = ResolvedStyle::new(Color::Ansi(5), Color::Reset, Attrs::new().with_bold());
    let id = p.register(style);
    assert_eq!(id.0, 16); // initial vec has 16 entries
    assert_eq!(p.resolve(id), style);
}

#[test]
fn palette_out_of_range_returns_default() {
    let p = Palette::new();
    let result = p.resolve(StyleId(999));
    assert_eq!(result, ResolvedStyle::default());
}

// --- GlyphSet tests ---

#[test]
fn glyph_set_set_and_resolve() {
    let mut gs = GlyphSet::new();
    let glyph = Glyph::Char('X');
    gs.set(GlyphId::BORDER_WINDOW, glyph);
    match gs.resolve(GlyphId::BORDER_WINDOW) {
        Glyph::Char(c) => assert_eq!(c, 'X'),
        _ => panic!("expected Char"),
    }
}

#[test]
fn glyph_set_register_returns_new_id() {
    let mut gs = GlyphSet::new();
    let glyph = Glyph::Pair('[', ']');
    let id = gs.register(glyph);
    assert_eq!(id.0, 16);
    match gs.resolve(id) {
        Glyph::Pair(l, r) => {
            assert_eq!(l, '[');
            assert_eq!(r, ']');
        }
        _ => panic!("expected Pair"),
    }
}

#[test]
fn glyph_set_out_of_range_returns_default() {
    let gs = GlyphSet::new();
    match gs.resolve(GlyphId(999)) {
        Glyph::Char(c) => assert_eq!(c, ' '),
        _ => panic!("expected default Char(' ')"),
    }
}

// --- BasicTheme tests ---

#[test]
fn basic_theme_default_construction() {
    let theme = BasicTheme::default();
    // Should resolve without panic
    let _ = theme.resolve_style(StyleId::DEFAULT);
    let _ = theme.resolve_glyph(GlyphId::BORDER_WINDOW);
}

#[test]
fn basic_theme_resolve_style() {
    let mut palette = Palette::new();
    let style = ResolvedStyle::new(Color::Rgb(10, 20, 30), Color::Ansi(0), Attrs::new());
    palette.set(StyleId::DEFAULT, style);
    let theme = BasicTheme::new(palette, GlyphSet::new());
    assert_eq!(theme.resolve_style(StyleId::DEFAULT), style);
}

#[test]
fn basic_theme_resolve_glyph() {
    let mut glyphs = GlyphSet::new();
    glyphs.set(GlyphId::ARROW_RIGHT, Glyph::Char('>'));
    let theme = BasicTheme::new(Palette::new(), glyphs);
    match theme.resolve_glyph(GlyphId::ARROW_RIGHT) {
        Glyph::Char(c) => assert_eq!(c, '>'),
        _ => panic!("expected Char"),
    }
}

#[test]
fn basic_theme_custom_palette_and_glyphs() {
    let mut palette = Palette::new();
    let custom_style = ResolvedStyle::new(Color::Ansi(1), Color::Ansi(2), Attrs::new().with_italic());
    palette.set(StyleId::SELECTION, custom_style);

    let mut glyphs = GlyphSet::new();
    glyphs.set(GlyphId::CHECKBOX_ON, Glyph::Char('✓'));

    let theme = BasicTheme::new(palette, glyphs);
    assert_eq!(theme.resolve_style(StyleId::SELECTION), custom_style);
    match theme.resolve_glyph(GlyphId::CHECKBOX_ON) {
        Glyph::Char(c) => assert_eq!(c, '✓'),
        _ => panic!("expected Char"),
    }
}
