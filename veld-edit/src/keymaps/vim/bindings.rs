//! VimBindings — configurable key bindings for the vim keymap.

use crate::command::{KeyBinding, KeymapConfig};

/// Stores custom key bindings for the vim keymap.
pub struct VimBindings {
    bindings: Vec<KeyBinding>,
}

impl VimBindings {
    pub fn new() -> Self {
        Self { bindings: Vec::new() }
    }
}

impl Default for VimBindings {
    fn default() -> Self {
        Self::new()
    }
}

impl KeymapConfig for VimBindings {
    fn bind(&mut self, binding: KeyBinding) {
        self.unbind(binding.mode(), binding.keys());
        self.bindings.push(binding);
    }

    fn unbind(&mut self, mode: &str, keys: &str) {
        self.bindings.retain(|b| b.mode() != mode || b.keys() != keys);
    }

    fn bindings_for_mode(&self, mode: &str) -> Vec<&KeyBinding> {
        self.bindings.iter().filter(|b| b.mode() == mode).collect()
    }
}
