use super::LineChars;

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
