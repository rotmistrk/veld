//! GlyphTier — rendering capability level.

/// Glyph rendering tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphTier {
    Ascii,
    Unicode,
    UnicodeExtended,
    Nerd,
}
