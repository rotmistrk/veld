//! KeySeq — a key sequence (one or more keys pressed in order).

use crate::event::KeyEvent;

/// A key sequence (one or more keys pressed in order).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeySeq(Vec<KeyEvent>);

impl KeySeq {
    pub fn single(key: KeyEvent) -> Self {
        Self(vec![key])
    }
    pub fn pair(first: KeyEvent, second: KeyEvent) -> Self {
        Self(vec![first, second])
    }
    pub fn from_vec(keys: Vec<KeyEvent>) -> Self {
        Self(keys)
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn keys(&self) -> &[KeyEvent] {
        &self.0
    }
}
