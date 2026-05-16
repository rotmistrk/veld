//! Fit — how an image fits within its bounding rect.

/// How an image fits within its bounding rect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fit {
    /// Stretch to fill rect (ignore aspect ratio).
    #[default]
    Fill,
    /// Fit within rect preserving aspect ratio (letterbox).
    Contain,
    /// Fill rect preserving aspect ratio (crop overflow).
    Cover,
    /// Native size, clipped to rect.
    None,
}
