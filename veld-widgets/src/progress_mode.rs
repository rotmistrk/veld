//! ProgressMode — display mode for ProgressBar.

/// Progress display mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProgressMode {
    /// Known completion percentage (0.0–1.0).
    Determinate,
    /// Unknown duration — animated bouncing indicator.
    Indeterminate,
}
