//! ServiceState — state of a background service.

/// State of a background service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState {
    /// Service not running (item hidden).
    Idle,
    /// Service starting (spinner).
    Starting,
    /// Service ready (checkmark).
    Ready,
    /// Service has an error (X mark).
    Error,
    /// Service working with known progress (0–100).
    Progress(u8),
}
