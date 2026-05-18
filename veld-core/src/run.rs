//! Run — app runner utilities (migration compat).

use std::sync::Arc;

/// Concrete waker that wraps a pipe fd for signaling the event loop.
#[derive(Clone)]
pub struct Waker {
    inner: Option<Arc<dyn crate::waker::Waker>>,
}

impl Waker {
    /// Create a waker wrapping a trait object.
    pub fn new(w: Arc<dyn crate::waker::Waker>) -> Self {
        Self { inner: Some(w) }
    }

    /// No-op waker (does nothing on wake).
    pub fn noop() -> Self {
        Self { inner: None }
    }

    /// Signal the event loop.
    pub fn wake(&self) {
        if let Some(w) = &self.inner {
            w.wake();
        }
    }
}
