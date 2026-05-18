use crate::style::{Glyph, GlyphId};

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
        #[allow(clippy::cast_possible_truncation)]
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
