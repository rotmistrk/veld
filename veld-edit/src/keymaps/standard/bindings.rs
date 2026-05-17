//! StandardBindings — configurable key bindings for the standard keymap.

use crate::command::{KeyBinding, KeymapConfig};

/// Stores custom key bindings for the standard keymap.
pub struct StandardBindings {
    bindings: Vec<KeyBinding>,
}

impl StandardBindings {
    pub fn new() -> Self {
        Self { bindings: Vec::new() }
    }
}

impl Default for StandardBindings {
    fn default() -> Self {
        Self::new()
    }
}

impl KeymapConfig for StandardBindings {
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
