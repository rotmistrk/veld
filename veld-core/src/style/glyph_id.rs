/// Opaque glyph-set index. Resolved through GlyphSet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GlyphId(pub u16);

impl GlyphId {
    pub const BORDER_WINDOW: Self = Self(0);
    pub const BORDER_DIALOG: Self = Self(1);
    pub const BORDER_SPLIT: Self = Self(2);
    pub const BORDER_FOCUSED: Self = Self(3);
    pub const SCROLLBAR_TRACK: Self = Self(4);
    pub const SCROLLBAR_THUMB: Self = Self(5);
    pub const CHECKBOX_OFF: Self = Self(6);
    pub const CHECKBOX_ON: Self = Self(7);
    pub const TAB_ACTIVE: Self = Self(8);
    pub const TAB_INACTIVE: Self = Self(9);
    pub const TREE_BRANCH: Self = Self(10);
    pub const TREE_LAST: Self = Self(11);
    pub const TREE_VERT: Self = Self(12);
    pub const ARROW_RIGHT: Self = Self(13);
    pub const PROGRESS: Self = Self(14);
    pub const ELLIPSIS: Self = Self(15);
}
