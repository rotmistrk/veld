//! Style system — StyleId, GlyphId, resolved Style, LineChars.

use crate::cell::{Attrs, Color};

/// Opaque style index. Resolved through Palette.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StyleId(pub u16);

impl StyleId {
    pub const DEFAULT: Self = Self(0);
    pub const BORDER: Self = Self(1);
    pub const BORDER_FOCUSED: Self = Self(2);
    pub const SELECTION: Self = Self(3);
    pub const SCROLLBAR: Self = Self(4);
    pub const SCROLLBAR_THUMB: Self = Self(5);
}

/// Opaque glyph-set index. Resolved through GlyphSet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GlyphId(pub u16);

impl GlyphId {
    pub const BORDER_WINDOW: Self = Self(0);
    pub const BORDER_DIALOG: Self = Self(1);
    pub const BORDER_SPLIT: Self = Self(2);
    pub const BORDER_FOCUSED: Self = Self(3);
    pub const SCROLLBAR: Self = Self(4);
}

/// Resolved style — concrete colors and attributes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResolvedStyle {
    pub fg: Color,
    pub bg: Color,
    pub attrs: Attrs,
}

/// Box-drawing characters for a line style.
#[derive(Clone, Copy, Debug)]
pub struct LineChars {
    pub h: char,
    pub v: char,
    pub tl: char,
    pub tr: char,
    pub bl: char,
    pub br: char,
    pub t_down: char,
    pub t_up: char,
    pub t_right: char,
    pub t_left: char,
    pub cross: char,
}

impl LineChars {
    /// Thin single-line box drawing.
    pub const THIN: Self = Self {
        h: '─', v: '│',
        tl: '┌', tr: '┐', bl: '└', br: '┘',
        t_down: '┬', t_up: '┴', t_right: '├', t_left: '┤',
        cross: '┼',
    };

    /// Double-line box drawing.
    pub const DOUBLE: Self = Self {
        h: '═', v: '║',
        tl: '╔', tr: '╗', bl: '╚', br: '╝',
        t_down: '╦', t_up: '╩', t_right: '╠', t_left: '╣',
        cross: '╬',
    };

    /// Rounded corners, thin lines.
    pub const ROUNDED: Self = Self {
        h: '─', v: '│',
        tl: '╭', tr: '╮', bl: '╰', br: '╯',
        t_down: '┬', t_up: '┴', t_right: '├', t_left: '┤',
        cross: '┼',
    };
}
