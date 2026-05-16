//! Size — width × height dimensions.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    w: u16,
    h: u16,
}

impl Size {
    pub fn new(w: u16, h: u16) -> Self {
        Self { w, h }
    }

    pub fn w(&self) -> u16 {
        self.w
    }

    pub fn h(&self) -> u16 {
        self.h
    }
}
