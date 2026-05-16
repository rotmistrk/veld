use super::{Attrs, Color};

/// Resolved style — concrete colors and attributes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResolvedStyle {
    fg: Color,
    bg: Color,
    attrs: Attrs,
}

impl ResolvedStyle {
    pub fn new(fg: Color, bg: Color, attrs: Attrs) -> Self {
        Self { fg, bg, attrs }
    }

    pub fn fg(&self) -> Color {
        self.fg
    }

    pub fn bg(&self) -> Color {
        self.bg
    }

    pub fn attrs(&self) -> Attrs {
        self.attrs
    }
}
