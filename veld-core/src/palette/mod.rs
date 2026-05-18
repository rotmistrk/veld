//! Palette — global theme palette (migration compat from TXV).
//!
//! Provides a global `palette()` function and nested style structs.
//! Long-term, views should use StyleId; this bridges the migration.

mod defs;
pub mod palette_style;

use std::sync::OnceLock;

pub use defs::{BasePalette, ChromePalette, InteractivePalette, Palette, PopupPalette, StatePalette};
pub use palette_style::PaletteStyle;

static PALETTE: OnceLock<Palette> = OnceLock::new();

/// Get the current global palette.
pub fn palette() -> &'static Palette {
    PALETTE.get_or_init(Palette::dark)
}

/// Set the global palette (must be called before first `palette()` access).
pub fn set_palette(p: Palette) {
    let _ = PALETTE.set(p);
}

/// Theme mode detection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}
