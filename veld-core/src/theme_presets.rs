//! Theme presets — predefined glyph sets and palette color schemes.

use crate::style::{Attrs, Color, Glyph, GlyphId, LineChars, ResolvedStyle, StyleId};
use crate::theme::{GlyphSet, Palette};

// ─── Glyph Presets ──────────────────────────────────────

/// Predefined glyph set families.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphPreset {
    /// Pure ASCII — works in any terminal.
    Ascii,
    /// Unicode box-drawing + common symbols.
    Extended,
    /// Nerd Font — requires patched font.
    Nerd,
}

impl GlyphPreset {
    pub fn build_glyph_set(self) -> GlyphSet {
        let mut gs = GlyphSet::new();
        match self {
            Self::Ascii => Self::fill_ascii(&mut gs),
            Self::Extended => Self::fill_extended(&mut gs),
            Self::Nerd => Self::fill_nerd(&mut gs),
        }
        gs
    }

    fn fill_ascii(gs: &mut GlyphSet) {
        gs.set(GlyphId::BORDER_WINDOW, Glyph::Line(LineChars::ASCII));
        gs.set(GlyphId::BORDER_DIALOG, Glyph::Line(LineChars::ASCII));
        gs.set(GlyphId::BORDER_SPLIT, Glyph::Line(LineChars::ASCII));
        gs.set(GlyphId::BORDER_FOCUSED, Glyph::Line(LineChars::ASCII));
        gs.set(GlyphId::SCROLLBAR_TRACK, Glyph::Char('|'));
        gs.set(GlyphId::SCROLLBAR_THUMB, Glyph::Char('#'));
        gs.set(GlyphId::CHECKBOX_OFF, Glyph::Char('['));
        gs.set(GlyphId::CHECKBOX_ON, Glyph::Char('x'));
        gs.set(GlyphId::TAB_ACTIVE, Glyph::Pair('[', ']'));
        gs.set(GlyphId::TAB_INACTIVE, Glyph::Pair(' ', ' '));
        gs.set(GlyphId::TREE_BRANCH, Glyph::Char('+'));
        gs.set(GlyphId::TREE_LAST, Glyph::Char('\\'));
        gs.set(GlyphId::TREE_VERT, Glyph::Char('|'));
        gs.set(GlyphId::ARROW_RIGHT, Glyph::Char('>'));
        gs.set(GlyphId::PROGRESS, Glyph::Segment(' ', '=', '#'));
        gs.set(GlyphId::ELLIPSIS, Glyph::Char('~'));
    }

    fn fill_extended(gs: &mut GlyphSet) {
        gs.set(GlyphId::BORDER_WINDOW, Glyph::Line(LineChars::THIN));
        gs.set(GlyphId::BORDER_DIALOG, Glyph::Line(LineChars::ROUNDED));
        gs.set(GlyphId::BORDER_SPLIT, Glyph::Line(LineChars::THIN));
        gs.set(GlyphId::BORDER_FOCUSED, Glyph::Line(LineChars::DOUBLE));
        gs.set(GlyphId::SCROLLBAR_TRACK, Glyph::Char('│'));
        gs.set(GlyphId::SCROLLBAR_THUMB, Glyph::Char('█'));
        gs.set(GlyphId::CHECKBOX_OFF, Glyph::Char('☐'));
        gs.set(GlyphId::CHECKBOX_ON, Glyph::Char('☑'));
        gs.set(GlyphId::TAB_ACTIVE, Glyph::Pair('▏', '▕'));
        gs.set(GlyphId::TAB_INACTIVE, Glyph::Pair(' ', ' '));
        gs.set(GlyphId::TREE_BRANCH, Glyph::Char('├'));
        gs.set(GlyphId::TREE_LAST, Glyph::Char('└'));
        gs.set(GlyphId::TREE_VERT, Glyph::Char('│'));
        gs.set(GlyphId::ARROW_RIGHT, Glyph::Char('▶'));
        gs.set(GlyphId::PROGRESS, Glyph::Segment('░', '▒', '█'));
        gs.set(GlyphId::ELLIPSIS, Glyph::Char('…'));
    }

    fn fill_nerd(gs: &mut GlyphSet) {
        // Start with Extended as base.
        Self::fill_extended(gs);
        // Override with Nerd Font glyphs where available.
        gs.set(GlyphId::CHECKBOX_OFF, Glyph::Char('\u{f096}')); //
        gs.set(GlyphId::CHECKBOX_ON, Glyph::Char('\u{f046}')); //
        gs.set(GlyphId::TAB_ACTIVE, Glyph::Pair('\u{e0b6}', '\u{e0b4}')); // ,
        gs.set(GlyphId::ARROW_RIGHT, Glyph::Char('\u{e0b1}')); //
    }
}

// ─── Color Mode Presets ─────────────────────────────────

/// Predefined color schemes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorMode {
    Dark,
    Light,
}

impl ColorMode {
    pub fn build_palette(self) -> Palette {
        let mut p = Palette::new();
        match self {
            Self::Dark => Self::fill_dark(&mut p),
            Self::Light => Self::fill_light(&mut p),
        }
        p
    }

    fn fill_dark(p: &mut Palette) {
        p.set(
            StyleId::DEFAULT,
            ResolvedStyle {
                fg: Color::Ansi(7),
                bg: Color::Ansi(0),
                attrs: Attrs::default(),
            },
        );
        p.set(
            StyleId::BORDER,
            ResolvedStyle {
                fg: Color::Ansi(8),
                bg: Color::Ansi(0),
                attrs: Attrs::default(),
            },
        );
        p.set(
            StyleId::BORDER_FOCUSED,
            ResolvedStyle {
                fg: Color::Ansi(15),
                bg: Color::Ansi(0),
                attrs: Attrs {
                    bold: true,
                    ..Attrs::default()
                },
            },
        );
        p.set(
            StyleId::SELECTION,
            ResolvedStyle {
                fg: Color::Ansi(15),
                bg: Color::Ansi(4),
                attrs: Attrs::default(),
            },
        );
        p.set(
            StyleId::SCROLLBAR,
            ResolvedStyle {
                fg: Color::Ansi(8),
                bg: Color::Ansi(0),
                attrs: Attrs::default(),
            },
        );
        p.set(
            StyleId::SCROLLBAR_THUMB,
            ResolvedStyle {
                fg: Color::Ansi(7),
                bg: Color::Ansi(0),
                attrs: Attrs::default(),
            },
        );
    }

    fn fill_light(p: &mut Palette) {
        p.set(
            StyleId::DEFAULT,
            ResolvedStyle {
                fg: Color::Ansi(0),
                bg: Color::Ansi(15),
                attrs: Attrs::default(),
            },
        );
        p.set(
            StyleId::BORDER,
            ResolvedStyle {
                fg: Color::Ansi(8),
                bg: Color::Ansi(15),
                attrs: Attrs::default(),
            },
        );
        p.set(
            StyleId::BORDER_FOCUSED,
            ResolvedStyle {
                fg: Color::Ansi(0),
                bg: Color::Ansi(15),
                attrs: Attrs {
                    bold: true,
                    ..Attrs::default()
                },
            },
        );
        p.set(
            StyleId::SELECTION,
            ResolvedStyle {
                fg: Color::Ansi(0),
                bg: Color::Ansi(6),
                attrs: Attrs::default(),
            },
        );
        p.set(
            StyleId::SCROLLBAR,
            ResolvedStyle {
                fg: Color::Ansi(7),
                bg: Color::Ansi(15),
                attrs: Attrs::default(),
            },
        );
        p.set(
            StyleId::SCROLLBAR_THUMB,
            ResolvedStyle {
                fg: Color::Ansi(8),
                bg: Color::Ansi(15),
                attrs: Attrs::default(),
            },
        );
    }
}
