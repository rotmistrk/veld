//! Theme trait and default implementation.

use crate::style::{Glyph, GlyphId, ResolvedStyle, StyleId};

/// Theme trait — resolves semantic IDs to concrete values.
/// Buffer and views depend on this trait, never on a concrete struct.
pub trait Theme: Send + Sync {
    fn resolve_style(&self, id: StyleId) -> ResolvedStyle;
    fn resolve_glyph(&self, id: GlyphId) -> Glyph;
}

/// System color mode — detected by backend or configured by user.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorMode {
    #[default]
    Dark,
    Light,
}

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
        Self::new(ColorMode::Dark.build_palette(), GlyphPreset::Extended.build_glyph_set())
    }
}

// ─── Palette ────────────────────────────────────────────

/// Maps StyleId → ResolvedStyle.
pub struct Palette {
    styles: Vec<ResolvedStyle>,
}

impl Palette {
    pub fn new() -> Self {
        Self {
            styles: vec![ResolvedStyle::default(); 16],
        }
    }

    pub fn resolve(&self, id: StyleId) -> ResolvedStyle {
        self.styles.get(id.0 as usize).copied().unwrap_or_default()
    }

    pub fn set(&mut self, id: StyleId, style: ResolvedStyle) {
        let idx = id.0 as usize;
        if idx >= self.styles.len() {
            self.styles.resize(idx + 1, ResolvedStyle::default());
        }
        self.styles[idx] = style;
    }

    pub fn register(&mut self, style: ResolvedStyle) -> StyleId {
        let id = StyleId(self.styles.len() as u16);
        self.styles.push(style);
        id
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self::new()
    }
}

// ─── GlyphSet ───────────────────────────────────────────

/// Maps GlyphId → Glyph. Extensible — app registers from 16+.
pub struct GlyphSet {
    entries: Vec<Glyph>,
}

impl GlyphSet {
    pub fn new() -> Self {
        Self {
            entries: vec![Glyph::default(); 16],
        }
    }

    pub fn resolve(&self, id: GlyphId) -> Glyph {
        self.entries.get(id.0 as usize).copied().unwrap_or_default()
    }

    pub fn set(&mut self, id: GlyphId, glyph: Glyph) {
        let idx = id.0 as usize;
        if idx >= self.entries.len() {
            self.entries.resize(idx + 1, Glyph::default());
        }
        self.entries[idx] = glyph;
    }

    pub fn register(&mut self, glyph: Glyph) -> GlyphId {
        let id = GlyphId(self.entries.len() as u16);
        self.entries.push(glyph);
        id
    }
}

impl Default for GlyphSet {
    fn default() -> Self {
        Self::new()
    }
}
