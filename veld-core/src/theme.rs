//! Theme — Palette + GlyphSet. Resolves semantic IDs to concrete values.

use crate::cell::{Attrs, Color};
use crate::style::{GlyphId, LineChars, ResolvedStyle, StyleId};

/// Maps StyleId → ResolvedStyle.
pub struct Palette {
    styles: Vec<ResolvedStyle>,
}

impl Palette {
    pub fn new() -> Self {
        let mut styles = Vec::with_capacity(16);
        // Reserve slots 0–15 with defaults.
        for _ in 0..16 {
            styles.push(ResolvedStyle::default());
        }
        Self { styles }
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

/// Maps GlyphId → LineChars.
pub struct GlyphSet {
    entries: Vec<LineChars>,
}

impl GlyphSet {
    pub fn new() -> Self {
        let mut entries = Vec::with_capacity(16);
        // Reserve slots 0–15 with thin as default.
        for _ in 0..16 {
            entries.push(LineChars::THIN);
        }
        Self { entries }
    }

    pub fn resolve(&self, id: GlyphId) -> LineChars {
        self.entries.get(id.0 as usize).copied().unwrap_or(LineChars::THIN)
    }

    pub fn set(&mut self, id: GlyphId, chars: LineChars) {
        let idx = id.0 as usize;
        if idx >= self.entries.len() {
            self.entries.resize(idx + 1, LineChars::THIN);
        }
        self.entries[idx] = chars;
    }

    pub fn register(&mut self, chars: LineChars) -> GlyphId {
        let id = GlyphId(self.entries.len() as u16);
        self.entries.push(chars);
        id
    }
}

impl Default for GlyphSet {
    fn default() -> Self {
        Self::new()
    }
}

/// Theme = Palette + GlyphSet. Independently switchable.
pub struct Theme {
    pub palette: Palette,
    pub glyphs: GlyphSet,
}

impl Theme {
    pub fn new() -> Self {
        Self {
            palette: Palette::new(),
            glyphs: GlyphSet::new(),
        }
    }

    /// Default theme with sensible colors and thin borders.
    pub fn default_theme() -> Self {
        let mut t = Self::new();
        t.palette.set(StyleId::DEFAULT, ResolvedStyle {
            fg: Color::Reset,
            bg: Color::Reset,
            attrs: Attrs::default(),
        });
        t.palette.set(StyleId::BORDER, ResolvedStyle {
            fg: Color::Ansi(7),
            bg: Color::Reset,
            attrs: Attrs::default(),
        });
        t.palette.set(StyleId::BORDER_FOCUSED, ResolvedStyle {
            fg: Color::Ansi(15),
            bg: Color::Reset,
            attrs: Attrs { bold: true, ..Attrs::default() },
        });
        t.glyphs.set(GlyphId::BORDER_WINDOW, LineChars::THIN);
        t.glyphs.set(GlyphId::BORDER_DIALOG, LineChars::ROUNDED);
        t.glyphs.set(GlyphId::BORDER_SPLIT, LineChars::THIN);
        t.glyphs.set(GlyphId::BORDER_FOCUSED, LineChars::DOUBLE);
        t
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::default_theme()
    }
}
