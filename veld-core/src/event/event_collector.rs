//! EventCollector — internal event buffer for GroupCore.

use std::sync::Mutex;

use super::parent_handle::ParentHandle;
use super::Event;

/// Concrete collector used internally by GroupCore.
pub(crate) struct EventCollector {
    pending: Mutex<Vec<Event>>,
}

impl EventCollector {
    pub(crate) fn new() -> Self {
        Self {
            pending: Mutex::new(Vec::new()),
        }
    }

    #[allow(dead_code)]
    pub(crate) fn drain(&self) -> Vec<Event> {
        let mut guard = self.pending.lock().unwrap_or_else(|p| p.into_inner());
        std::mem::take(&mut *guard)
    }
}

impl ParentHandle for EventCollector {
    fn put_event(&self, event: Event) {
        self.pending.lock().unwrap_or_else(|p| p.into_inner()).push(event);
    }

    fn mark_dirty(&self) {
        // Propagation handled by GroupParentHandle.
    }
}
