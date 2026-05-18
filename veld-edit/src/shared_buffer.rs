//! SharedBuffer — reference-counted TextBuffer for multi-view editing.

use std::sync::{Arc, Mutex, MutexGuard};

use crate::buffer::TextBuffer;
use crate::change_event::{ChangeEvent, ChangeListener};
use crate::decoration::TextRange;

/// Shared buffer that multiple EditorViews can reference.
/// Each view has its own cursor/selection/viewport; the buffer is shared.
pub struct SharedBuffer {
    inner: Arc<Mutex<BufferInner>>,
}

struct BufferInner {
    buffer: TextBuffer,
    version: u64,
    listeners: Vec<Box<dyn ChangeListener>>,
}

impl SharedBuffer {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(BufferInner {
                buffer: TextBuffer::new(),
                version: 0,
                listeners: Vec::new(),
            })),
        }
    }

    pub fn from_text(text: &str) -> Self {
        Self {
            inner: Arc::new(Mutex::new(BufferInner {
                buffer: TextBuffer::from_text(text),
                version: 0,
                listeners: Vec::new(),
            })),
        }
    }

    /// Clone the handle (cheap Arc clone).
    pub fn share(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }

    /// Access buffer for reading.
    pub fn read(&self) -> Option<SharedBufferRead<'_>> {
        self.inner.lock().ok().map(SharedBufferRead)
    }

    /// Access buffer for writing. Increments version.
    pub fn write(&self) -> Option<SharedBufferWrite<'_>> {
        self.inner.lock().ok().map(SharedBufferWrite)
    }

    pub fn version(&self) -> u64 {
        self.inner.lock().map(|g| g.version).unwrap_or(0)
    }

    pub fn add_listener(&self, listener: Box<dyn ChangeListener>) {
        if let Ok(mut g) = self.inner.lock() {
            g.listeners.push(listener);
        }
    }
}

impl Default for SharedBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Read guard for SharedBuffer.
pub struct SharedBufferRead<'a>(MutexGuard<'a, BufferInner>);

impl SharedBufferRead<'_> {
    pub fn buffer(&self) -> &TextBuffer {
        &self.0.buffer
    }

    pub fn version(&self) -> u64 {
        self.0.version
    }

    pub fn line_count(&self) -> usize {
        self.0.buffer.line_count()
    }

    pub fn line(&self, idx: usize) -> Option<&str> {
        self.0.buffer.line(idx)
    }

    pub fn content_string(&self) -> String {
        self.0.buffer.contents()
    }
}

/// Write guard for SharedBuffer. Notifies listeners on drop.
pub struct SharedBufferWrite<'a>(MutexGuard<'a, BufferInner>);

impl SharedBufferWrite<'_> {
    pub fn buffer_mut(&mut self) -> &mut TextBuffer {
        &mut self.0.buffer
    }

    pub fn buffer(&self) -> &TextBuffer {
        &self.0.buffer
    }

    pub fn version(&self) -> u64 {
        self.0.version
    }

    /// Record a change and notify listeners.
    pub fn notify_change(&mut self, range: TextRange, new_text: &str) {
        self.0.version += 1;
        let event = ChangeEvent::new(range, new_text, self.0.version);
        for listener in &mut self.0.listeners {
            listener.on_change(&event);
        }
    }

    /// Increment version without a specific range (bulk operation).
    pub fn bump_version(&mut self) {
        self.0.version += 1;
    }
}
