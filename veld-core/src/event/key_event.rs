use super::{KeyCode, KeyMod};

/// Key event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyEvent {
    code: KeyCode,
    modifiers: KeyMod,
}

impl KeyEvent {
    pub fn new(code: KeyCode, modifiers: KeyMod) -> Self {
        Self { code, modifiers }
    }

    pub fn code(&self) -> KeyCode {
        self.code
    }

    pub fn modifiers(&self) -> KeyMod {
        self.modifiers
    }
}
