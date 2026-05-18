//! Veld TUI framework core.
//!
//! Pure logic. Zero I/O. Defines traits, generics, Buffer, geometry, events,
//! style/theme system, layout, and backend abstraction.

pub mod backend;
pub mod buffer;
pub mod cell;
pub mod close_result;
pub mod completer;
pub mod completion;
pub mod compositable;
pub mod drawable;
pub mod event;
pub mod event_sink;
pub mod focus;
pub mod geometry;
pub mod glyph_tier;
pub mod glyphs;
pub mod group;
pub mod group_chrome;
pub mod group_state;
pub mod key_lookup;
pub mod key_seq;
pub mod keymap;
pub mod layout;
pub mod leaf;
pub(crate) mod line_connect;
pub mod message;
pub mod msg_level;
pub mod palette;
pub mod prelude;
pub mod program;
pub mod region;
pub mod run;
pub mod style;
pub mod theme;
pub mod theme_presets;
pub mod token_map;
pub mod view;
#[macro_use]
pub mod view_macros;
pub mod view_state;
pub mod waker;

#[cfg(test)]
mod blit_tests;
#[cfg(test)]
mod border_tests;
#[cfg(test)]
mod graphics_tests;
#[cfg(test)]
mod gravity_tests;
#[cfg(test)]
mod layout_tests;
#[cfg(test)]
mod line_connect_tests;
#[cfg(test)]
mod region_tests;
#[cfg(test)]
mod style_tests;
#[cfg(test)]
mod theme_tests;
#[cfg(test)]
mod wide_char_tests;
