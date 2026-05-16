use crate::style::{Glyph, GlyphId, ResolvedStyle, StyleId};

use super::{GlyphSet, Palette, Theme};

/// Concrete theme built from Palette + GlyphSet. Implements Theme trait.
pub struct BasicTheme {
    palette: Palette,
    glyphs: GlyphSet,
}

impl BasicTheme {
    pub fn new(palette: Palette, glyphs: GlyphSet) -> Self {
        Self { palette, glyphs }
    }

    pub fn palette(&self) -> &Palette {
        &self.palette
    }

    pub fn palette_mut(&mut self) -> &mut Palette {
        &mut self.palette
    }

    pub fn glyphs(&self) -> &GlyphSet {
        &self.glyphs
    }

    pub fn glyphs_mut(&mut self) -> &mut GlyphSet {
        &mut self.glyphs
    }
}

impl Theme for BasicTheme {
    fn resolve_style(&self, id: StyleId) -> ResolvedStyle {
        self.palette.resolve(id)
    }

    fn resolve_glyph(&self, id: GlyphId) -> Glyph {
        self.glyphs.resolve(id)
    }
}

impl Default for BasicTheme {
    fn default() -> Self {
        use crate::theme_presets::{ColorMode, GlyphPreset};
        Self::new(ColorMode::Dark.build_palette(), GlyphPreset::Unicode.build_glyph_set())
    }
}
