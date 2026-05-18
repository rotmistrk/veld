//! StatusAction — result of a StatusItem handling an event.

use std::any::Any;

/// Action returned by a StatusItem after handling an event.
pub enum StatusAction {
    /// Event was not relevant to this item.
    Ignored,
    /// Event was consumed, no further action.
    Consumed,
    /// Emit a command to the parent with optional payload.
    Emit(u16, Option<Box<dyn Any + Send>>),
    /// Request exclusive mode (item takes over the bar).
    Activate,
    /// Release exclusive mode.
    Deactivate,
}
