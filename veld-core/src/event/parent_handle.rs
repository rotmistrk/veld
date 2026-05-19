//! ParentHandle — trait for child→parent communication.

use super::Event;

/// Everything a child needs from its parent. Trait, not struct.
pub trait ParentHandle: Send + Sync {
    fn put_event(&self, event: Event);
    fn mark_dirty(&self);
}
