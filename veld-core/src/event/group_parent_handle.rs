//! GroupParentHandle — propagates dirty flags up the tree.

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::event_collector::EventCollector;
use super::parent_handle::ParentHandle;
use super::Event;

/// Parent handle that propagates dirty upward through the tree.
pub(crate) struct GroupParentHandle {
    collector: Arc<EventCollector>,
    tree_dirty: Arc<AtomicBool>,
    parent: Option<Arc<dyn ParentHandle>>,
}

impl GroupParentHandle {
    pub(crate) fn new(
        collector: Arc<EventCollector>,
        tree_dirty: Arc<AtomicBool>,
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
