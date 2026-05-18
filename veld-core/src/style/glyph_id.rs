/// Opaque glyph-set index. Resolved through GlyphSet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GlyphId(pub u16);

impl GlyphId {
    // ─── Framework-reserved: 0–31 ───────────────────────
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
    pub const DIVIDER_VERT: Self = Self(16);
    pub const DIVIDER_HORIZ: Self = Self(17);
    pub const TAB_SEPARATOR: Self = Self(18);
    pub const GUTTER_SEPARATOR: Self = Self(19);
    pub const WRAP_INDICATOR: Self = Self(20);
    pub const DROPDOWN_ARROW: Self = Self(21);
    pub const SPINNER: Self = Self(22);
    pub const DIAG_ERROR: Self = Self(23);
    pub const DIAG_WARNING: Self = Self(24);
    pub const DIAG_INFO: Self = Self(25);
    pub const DIAG_HINT: Self = Self(26);
    pub const GIT_ADDED: Self = Self(27);
    pub const GIT_MODIFIED: Self = Self(28);
    pub const GIT_DELETED: Self = Self(29);
    pub const CORNER_TL: Self = Self(30);
    pub const CORNER_BR: Self = Self(31);
    // App-defined IDs start at 32.
}
