/// Weight for distributing extra space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stretch {
    h: u16,
    v: u16,
}

impl Stretch {
    pub fn new(h: u16, v: u16) -> Self {
        Self { h, v }
    }

    pub fn h(&self) -> u16 {
        self.h
    }
    pub fn v(&self) -> u16 {
        self.v
    }
}

impl Default for Stretch {
    fn default() -> Self {
        Self { h: 1, v: 1 }
    }
}
