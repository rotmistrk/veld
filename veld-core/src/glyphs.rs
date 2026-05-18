//! Glyphs — global glyph set (migration compat from TXV).

use std::sync::OnceLock;

pub use crate::glyph_tier::GlyphTier;

/// Set of glyphs for the current tier.
#[derive(Clone, Debug)]
pub struct GlyphSet {
    tier: GlyphTier,
}

impl GlyphSet {
    pub fn from_tier(tier: GlyphTier) -> Self {
        Self { tier }
    }
    pub fn tier(&self) -> GlyphTier {
        self.tier
    }
}

static GLYPHS: OnceLock<GlyphSet> = OnceLock::new();

/// Get the current global glyph set.
pub fn glyphs() -> &'static GlyphSet {
    GLYPHS.get_or_init(|| GlyphSet::from_tier(detect_glyph_tier()))
}

/// Set the global glyph set.
pub fn set_glyphs(g: GlyphSet) {
    let _ = GLYPHS.set(g);
}

/// Detect the best glyph tier for the current terminal.
pub fn detect_glyph_tier() -> GlyphTier {
    if std::env::var("NERD_FONTS").is_ok() {
        return GlyphTier::Nerd;
    }
    GlyphTier::Unicode
}
