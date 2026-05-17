//! Veld terminal rendering backend.

pub mod backend;
mod crossterm_backend;
mod event_convert;
mod style_convert;

pub use crossterm_backend::CrosstermBackend;

#[cfg(test)]
mod event_convert_tests;
#[cfg(test)]
mod style_convert_tests;
