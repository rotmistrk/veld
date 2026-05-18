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
        gs.set(GlyphId::DIVIDER_VERT, Glyph::Char('|'));
        gs.set(GlyphId::DIVIDER_HORIZ, Glyph::Char('-'));
        gs.set(GlyphId::TAB_SEPARATOR, Glyph::Char('|'));
        gs.set(GlyphId::GUTTER_SEPARATOR, Glyph::Char('|'));
        gs.set(GlyphId::WRAP_INDICATOR, Glyph::Char('\\'));
        gs.set(GlyphId::DROPDOWN_ARROW, Glyph::Char('v'));
        gs.set(GlyphId::SPINNER, Glyph::Seq(vec!['|', '/', '-', '\\']));
        gs.set(GlyphId::DIAG_ERROR, Glyph::Char('E'));
        gs.set(GlyphId::DIAG_WARNING, Glyph::Char('W'));
        gs.set(GlyphId::DIAG_INFO, Glyph::Char('I'));
        gs.set(GlyphId::DIAG_HINT, Glyph::Char('H'));
        gs.set(GlyphId::GIT_ADDED, Glyph::Char('+'));
        gs.set(GlyphId::GIT_MODIFIED, Glyph::Char('~'));
        gs.set(GlyphId::GIT_DELETED, Glyph::Char('-'));
        gs.set(GlyphId::CORNER_TL, Glyph::Char('+'));
        gs.set(GlyphId::CORNER_BR, Glyph::Char('+'));
    }

    fn fill_unicode(gs: &mut GlyphSet) {
        gs.set(GlyphId::BORDER_WINDOW, Glyph::Line(LineChars::THIN));
        gs.set(GlyphId::BORDER_DIALOG, Glyph::Line(LineChars::ROUNDED));
        gs.set(GlyphId::BORDER_SPLIT, Glyph::Line(LineChars::THIN));
        gs.set(GlyphId::BORDER_FOCUSED, Glyph::Line(LineChars::DOUBLE));
        gs.set(GlyphId::SCROLLBAR_TRACK, Glyph::Char('\u{2502}'));
        gs.set(GlyphId::SCROLLBAR_THUMB, Glyph::Char('\u{2588}'));
        gs.set(GlyphId::CHECKBOX_OFF, Glyph::Char('\u{2610}'));
        gs.set(GlyphId::CHECKBOX_ON, Glyph::Char('\u{2611}'));
        gs.set(GlyphId::TAB_ACTIVE, Glyph::Pair('\u{258f}', '\u{2595}'));
        gs.set(GlyphId::TAB_INACTIVE, Glyph::Pair(' ', ' '));
        gs.set(GlyphId::TREE_BRANCH, Glyph::Char('\u{251c}'));
        gs.set(GlyphId::TREE_LAST, Glyph::Char('\u{2514}'));
        gs.set(GlyphId::TREE_VERT, Glyph::Char('\u{2502}'));
        gs.set(GlyphId::ARROW_RIGHT, Glyph::Char('\u{25b6}'));
        gs.set(GlyphId::PROGRESS, Glyph::Segment('\u{2591}', '\u{2592}', '\u{2588}'));
        gs.set(GlyphId::ELLIPSIS, Glyph::Char('\u{2026}'));
        gs.set(GlyphId::DIVIDER_VERT, Glyph::Char('\u{2502}'));
        gs.set(GlyphId::DIVIDER_HORIZ, Glyph::Char('\u{2500}'));
        gs.set(GlyphId::TAB_SEPARATOR, Glyph::Char('\u{2502}'));
        gs.set(GlyphId::GUTTER_SEPARATOR, Glyph::Char('\u{2502}'));
        gs.set(GlyphId::WRAP_INDICATOR, Glyph::Char('\u{21b5}'));
        gs.set(GlyphId::DROPDOWN_ARROW, Glyph::Char('\u{25be}'));
        gs.set(
            GlyphId::SPINNER,
            Glyph::Seq(vec!['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏']),
        );
        gs.set(GlyphId::DIAG_ERROR, Glyph::Char('\u{2716}')); // ✖
        gs.set(GlyphId::DIAG_WARNING, Glyph::Char('\u{26a0}')); // ⚠
        gs.set(GlyphId::DIAG_INFO, Glyph::Char('\u{2139}')); // ℹ
        gs.set(GlyphId::DIAG_HINT, Glyph::Char('\u{2024}')); // ‣
        gs.set(GlyphId::GIT_ADDED, Glyph::Char('\u{271a}')); // ✚
        gs.set(GlyphId::GIT_MODIFIED, Glyph::Char('\u{25cf}')); // ●
        gs.set(GlyphId::GIT_DELETED, Glyph::Char('\u{2716}')); // ✖
        gs.set(GlyphId::CORNER_TL, Glyph::Char('\u{256d}')); // ╭
        gs.set(GlyphId::CORNER_BR, Glyph::Char('\u{256f}')); // ╯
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
