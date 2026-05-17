/// Opaque style index. Resolved through Palette.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StyleId(pub u16);

impl StyleId {
    pub const DEFAULT: Self = Self(0);
    pub const BORDER: Self = Self(1);
    pub const BORDER_FOCUSED: Self = Self(2);
    pub const SELECTION: Self = Self(3);
    pub const SCROLLBAR: Self = Self(4);
    pub const SCROLLBAR_THUMB: Self = Self(5);
    pub const CURSOR: Self = Self(6);
}
