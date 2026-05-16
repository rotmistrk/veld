use crate::style::{Glyph, GlyphId, LineChars};
use crate::theme::GlyphSet;

/// Predefined glyph set families.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphPreset {
    /// Pure ASCII — works in any terminal.
    Ascii,
    /// Unicode box-drawing + common symbols. No special font needed.
    Unicode,
    /// Nerd Font — requires patched font (powerline glyphs).
    Nerd,
}

impl GlyphPreset {
    pub fn build_glyph_set(self) -> GlyphSet {
        let mut gs = GlyphSet::new();
        match self {
            Self::Ascii => Self::fill_ascii(&mut gs),
            Self::Unicode => Self::fill_unicode(&mut gs),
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

    fn fill_unicode(gs: &mut GlyphSet) {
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
        // Start with Unicode as base.
        Self::fill_unicode(gs);
        // Override with Nerd Font glyphs where available.
        gs.set(GlyphId::CHECKBOX_OFF, Glyph::Char('\u{f096}')); //
        gs.set(GlyphId::CHECKBOX_ON, Glyph::Char('\u{f046}')); //
        gs.set(GlyphId::TAB_ACTIVE, Glyph::Pair('\u{e0b6}', '\u{e0b4}')); // ,
        gs.set(GlyphId::ARROW_RIGHT, Glyph::Char('\u{e0b1}')); //
    }
}
