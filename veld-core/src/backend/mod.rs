//! Backend trait and display abstractions — lives in core so all backend
//! crates (terminal, X11, Aqua, iOS) implement the same interface.

mod cell_metrics;
mod clipboard;
mod display_info;
mod traits;

pub use cell_metrics::CellMetrics;
pub use clipboard::Clipboard;
pub use display_info::DisplayInfo;
pub use traits::Backend;
