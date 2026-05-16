use crate::style::{Glyph, GlyphId, ResolvedStyle, StyleId};

/// Theme trait — resolves semantic IDs to concrete values.
/// Buffer and views depend on this trait, never on a concrete struct.
pub trait Theme: Send + Sync {
    fn resolve_style(&self, id: StyleId) -> ResolvedStyle;
    fn resolve_glyph(&self, id: GlyphId) -> Glyph;
}
