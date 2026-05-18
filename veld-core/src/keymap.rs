//! Keymap — replaceable key-to-command bindings.
//!
//! Views look up key events in a Keymap to find the command to execute.
//! The app provides different Keymap instances for vim/emacs/standard modes.

use std::collections::HashMap;

use crate::event::{KeyCode, KeyEvent, KeyMod};
use crate::key_lookup::KeyLookup;
use crate::key_seq::KeySeq;

/// Replaceable key-to-command mapping.
pub struct Keymap {
    bindings: HashMap<KeySeq, u16>,
    prefixes: HashMap<Vec<KeyEvent>, ()>,
}

impl Keymap {
    pub fn new() -> Self {
        Self {
            bindings: HashMap::new(),
            prefixes: HashMap::new(),
        }
    }

    /// Bind a single key to a command.
    pub fn bind(&mut self, key: KeyEvent, command: u16) {
        self.bindings.insert(KeySeq::single(key), command);
    }

    /// Bind a key sequence to a command.
    pub fn bind_seq(&mut self, seq: KeySeq, command: u16) {
        for i in 1..seq.len() {
            self.prefixes.insert(seq.keys()[..i].to_vec(), ());
        }
        self.bindings.insert(seq, command);
    }

    /// Look up a key sequence.
    pub fn lookup(&self, seq: &[KeyEvent]) -> KeyLookup {
        let key_seq = KeySeq::from_vec(seq.to_vec());
        if let Some(&cmd) = self.bindings.get(&key_seq) {
            return KeyLookup::Bound(cmd);
        }
        if self.prefixes.contains_key(seq) {
            return KeyLookup::Prefix;
        }
        KeyLookup::Unbound
    }

    /// Look up a single key.
    pub fn lookup_key(&self, key: &KeyEvent) -> KeyLookup {
        self.lookup(&[*key])
    }

    /// Remove a binding.
    pub fn unbind(&mut self, seq: &KeySeq) {
        self.bindings.remove(seq);
    }

    /// Clear all bindings.
    pub fn clear(&mut self) {
        self.bindings.clear();
        self.prefixes.clear();
    }

    /// Number of bindings.
    pub fn len(&self) -> usize {
        self.bindings.len()
    }
    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }

    /// Iterate all bindings.
    pub fn iter(&self) -> impl Iterator<Item = (&KeySeq, &u16)> {
        self.bindings.iter()
    }
}

impl Default for Keymap {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper to build KeyEvent values concisely.
pub fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyMod::new(false, false, false))
}

/// Helper: Ctrl+key.
pub fn ctrl(ch: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(ch), KeyMod::new(true, false, false))
}

/// Helper: Alt+key.
pub fn alt(ch: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(ch), KeyMod::new(false, true, false))
}
