use crate::style::{ResolvedStyle, StyleId};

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
        #[allow(clippy::cast_possible_truncation)]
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
