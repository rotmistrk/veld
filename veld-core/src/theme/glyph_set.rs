use crate::style::{Glyph, GlyphId};

/// Maps GlyphId → Glyph. Extensible — app registers from 16+.
pub struct GlyphSet {
    entries: Vec<Glyph>,
}

impl GlyphSet {
    pub fn new() -> Self {
        Self {
            entries: vec![Glyph::default(); 32],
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
        let id = GlyphId(u16::try_from(self.entries.len()).unwrap_or(u16::MAX));
        self.entries.push(glyph);
        id
    }
}

impl Default for GlyphSet {
    fn default() -> Self {
        Self::new()
    }
}
