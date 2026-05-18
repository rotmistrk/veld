//! PaletteStyle — optional fg/bg/attrs triplet.

use crate::style::{Attrs, Color, ResolvedStyle};

/// A style with optional components. Resolves against a base style.
#[derive(Clone, Copy, Debug, Default)]
pub struct PaletteStyle {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub attrs: Option<Attrs>,
}

impl PaletteStyle {
    pub const fn new(fg: Option<Color>, bg: Option<Color>, attrs: Option<Attrs>) -> Self {
        Self { fg, bg, attrs }
    }

    pub const fn fg(color: Color) -> Self {
        Self {
            fg: Some(color),
            bg: None,
            attrs: None,
        }
    }

    pub const fn bg(color: Color) -> Self {
        Self {
            fg: None,
            bg: Some(color),
            attrs: None,
        }
    }

    pub fn to_style(&self) -> ResolvedStyle {
        self.resolve(&ResolvedStyle::default())
    }

    pub fn resolve(&self, base: &ResolvedStyle) -> ResolvedStyle {
        ResolvedStyle::new(
            self.fg.unwrap_or(base.fg()),
            self.bg.unwrap_or(base.bg()),
            self.attrs.unwrap_or(base.attrs()),
        )
    }

    pub fn merge(&self, overlay: &PaletteStyle) -> PaletteStyle {
        PaletteStyle {
            fg: overlay.fg.or(self.fg),
            bg: overlay.bg.or(self.bg),
            attrs: overlay.attrs.or(self.attrs),
        }
    }
}
