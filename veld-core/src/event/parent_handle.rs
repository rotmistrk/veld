use std::sync::{Arc, Mutex};

use super::Event;

/// Everything a child needs from its parent. Trait, not struct.
pub trait ParentHandle: Send + Sync {
    fn put_event(&self, event: Event);
    fn mark_dirty(&self);
}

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

    #[allow(dead_code)] // Used by Program loop (not yet implemented)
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

/// Parent handle that propagates dirty upward through the tree.
pub(crate) struct GroupParentHandle {
    collector: Arc<EventCollector>,
    tree_dirty: Arc<std::sync::atomic::AtomicBool>,
    parent: Option<Arc<dyn ParentHandle>>,
}

impl GroupParentHandle {
    pub(crate) fn new(
        collector: Arc<EventCollector>,
        tree_dirty: Arc<std::sync::atomic::AtomicBool>,
        parent: Option<Arc<dyn ParentHandle>>,
    ) -> Self {
        Self {
            collector,
            tree_dirty,
            parent,
        }
    }
}

impl ParentHandle for GroupParentHandle {
    fn put_event(&self, event: Event) {
        self.collector.put_event(event);
    }

    fn mark_dirty(&self) {
        use std::sync::atomic::Ordering;
        if !self.tree_dirty.swap(true, Ordering::Relaxed) {
            if let Some(p) = &self.parent {
                p.mark_dirty();
            }
        }
    }
}
