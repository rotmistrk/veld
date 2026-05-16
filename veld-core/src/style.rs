//! Style system — StyleId, GlyphId, resolved Style, Glyph, LineChars.

/// Terminal color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Color {
    #[default]
    Reset,
    Ansi(u8),
    Rgb(u8, u8, u8),
    /// Graphic-through: backend skips bg fill, graphic shows behind text.
    Transparent,
}

/// Text attributes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attrs {
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub reverse: bool,
    pub strikethrough: bool,
}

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
    pub const SCROLLBAR_TRACK: Self = Self(4);
    pub const SCROLLBAR_THUMB: Self = Self(5);
    pub const CHECKBOX_OFF: Self = Self(6);
    pub const CHECKBOX_ON: Self = Self(7);
    pub const TAB_ACTIVE: Self = Self(8);
    pub const TAB_INACTIVE: Self = Self(9);
    pub const TREE_BRANCH: Self = Self(10);
    pub const TREE_LAST: Self = Self(11);
    pub const TREE_VERT: Self = Self(12);
    pub const ARROW_RIGHT: Self = Self(13);
    pub const PROGRESS: Self = Self(14);
    pub const ELLIPSIS: Self = Self(15);
}

/// Resolved style — concrete colors and attributes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResolvedStyle {
    pub fg: Color,
    pub bg: Color,
    pub attrs: Attrs,
}

/// What a GlyphId resolves to.
#[derive(Clone, Copy, Debug)]
pub enum Glyph {
    /// Single character (checkbox, arrow, ellipsis).
    Char(char),
    /// Character pair (tab caps: left + right).
    Pair(char, char),
    /// Box-drawing line set.
    Line(LineChars),
    /// Progress bar segments: empty, partial, full.
    Segment(char, char, char),
}

impl Default for Glyph {
    fn default() -> Self {
        Self::Char(' ')
    }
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
    pub const ASCII: Self = Self {
        h: '-',
        v: '|',
        tl: '+',
        tr: '+',
        bl: '+',
        br: '+',
        t_down: '+',
        t_up: '+',
        t_right: '+',
        t_left: '+',
        cross: '+',
    };

    pub const THIN: Self = Self {
        h: '─',
        v: '│',
        tl: '┌',
        tr: '┐',
        bl: '└',
        br: '┘',
        t_down: '┬',
        t_up: '┴',
        t_right: '├',
        t_left: '┤',
        cross: '┼',
    };

    pub const DOUBLE: Self = Self {
        h: '═',
        v: '║',
        tl: '╔',
        tr: '╗',
        bl: '╚',
        br: '╝',
        t_down: '╦',
        t_up: '╩',
        t_right: '╠',
        t_left: '╣',
        cross: '╬',
    };

    pub const ROUNDED: Self = Self {
        h: '─',
        v: '│',
        tl: '╭',
        tr: '╮',
        bl: '╰',
        br: '╯',
        t_down: '┬',
        t_up: '┴',
        t_right: '├',
        t_left: '┤',
        cross: '┼',
    };
}
