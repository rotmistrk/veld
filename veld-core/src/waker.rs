//! Waker trait — wake the event loop from any thread.
//!
//! Implemented by veld-platform (PipeWaker for terminal backends).
//! MCP and LSP hold Arc<dyn Waker> to signal the main thread.

/// Wake the event loop from a background thread.
///
/// Implementations must be cheap to clone and safe to call from any thread.
pub trait Waker: Send + Sync {
    /// Signal the event loop to wake up and process pending work.
    fn wake(&self);
}
