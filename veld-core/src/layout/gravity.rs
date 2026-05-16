//! Gravity — child positioning within its allocated slot.

/// How a child is positioned within its slot when smaller than the slot.
/// Fill (default) stretches to fill. Compass points anchor at preferred size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gravity {
    /// Stretch to fill the entire slot (default).
    #[default]
    Fill,
    NW,
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    Center,
}
