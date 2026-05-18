//! EventSink — thread-safe event queue for emitting events.

use std::sync::{Arc, Mutex};

use crate::event::Event;

/// Thread-safe event queue. Views push events here; the event loop drains them.
#[derive(Clone)]
pub struct EventSink {
    events: Arc<Mutex<Vec<Event>>>,
}

impl EventSink {
    pub fn new() -> Self {
        Self {
            events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn push(&self, event: Event) {
        if let Ok(mut q) = self.events.lock() {
            q.push(event);
        }
    }

    pub fn drain(&self) -> Vec<Event> {
        self.events
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default()
    }
}

impl Default for EventSink {
    fn default() -> Self {
        Self::new()
    }
}
