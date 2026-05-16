use crate::style::{ResolvedStyle, StyleId};
use crate::theme::Palette;

use super::TokenClass;

/// Maps TokenClass → StyleId. Populated by app from LSP theme config.
pub struct TokenMap {
    entries: [Option<StyleId>; 16],
}

impl TokenMap {
    pub fn new() -> Self {
        Self { entries: [None; 16] }
    }

    /// Register a token class with a concrete style, returns its StyleId.
    pub fn register(&mut self, class: TokenClass, style: ResolvedStyle, palette: &mut Palette) -> StyleId {
        let id = palette.register(style);
        self.entries[class as usize] = Some(id);
        id
    }

    /// Look up StyleId for a token class. Falls back to DEFAULT.
    pub fn resolve(&self, class: TokenClass) -> StyleId {
        self.entries[class as usize].unwrap_or(StyleId::DEFAULT)
    }
}

impl Default for TokenMap {
    fn default() -> Self {
        Self::new()
    }
}
