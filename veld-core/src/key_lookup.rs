//! KeyLookup — result of looking up a key in the keymap.

/// Result of looking up a key in the keymap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyLookup {
    /// No binding for this key (sequence).
    Unbound,
    /// Key is a prefix — more keys needed.
    Prefix,
    /// Bound to a command.
    Bound(u16),
}
