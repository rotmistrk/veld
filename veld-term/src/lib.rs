//! veld-term — PTY terminal emulation for veld.
//!
//! Provides:
//! - PtySession: spawn processes, read/write/resize via portable-pty
//! - TermGrid: VTE-based terminal emulator (parser → cell grid + scrollback)
//! - TerminalView: LeafContent widget rendering a live terminal
//! - key_encode: translate veld KeyEvents → terminal escape sequences

pub mod grid;
pub mod key_encode;
pub mod session;
pub mod terminal_view;

#[cfg(test)]
mod session_tests;

pub use grid::{TCell, TermGrid};
pub use session::PtySession;
pub use terminal_view::TerminalView;
