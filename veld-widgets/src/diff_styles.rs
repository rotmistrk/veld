//! DiffStyles — style configuration for diff rendering.

use veld_core::style::StyleId;

/// StyleIds for diff rendering.
pub struct DiffStyles {
    added: StyleId,
    removed: StyleId,
    context: StyleId,
    hunk_header: StyleId,
    current_hunk: StyleId,
}

impl DiffStyles {
    pub fn new(added: StyleId, removed: StyleId, hunk_header: StyleId) -> Self {
        Self {
            added,
            removed,
            context: StyleId::DEFAULT,
            hunk_header,
            current_hunk: StyleId::CURRENT_LINE,
        }
    }

    pub fn added(&self) -> StyleId {
        self.added
    }
    pub fn removed(&self) -> StyleId {
        self.removed
    }
    pub fn context(&self) -> StyleId {
        self.context
    }
    pub fn hunk_header(&self) -> StyleId {
        self.hunk_header
    }
    pub fn current_hunk(&self) -> StyleId {
        self.current_hunk
    }
}

impl Default for DiffStyles {
    fn default() -> Self {
        Self {
            added: StyleId(13),
            removed: StyleId(14),
            context: StyleId::DEFAULT,
            hunk_header: StyleId::BORDER,
            current_hunk: StyleId::CURRENT_LINE,
        }
    }
}
