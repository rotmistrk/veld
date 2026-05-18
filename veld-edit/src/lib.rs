//! veld-edit — keymap-agnostic text editor engine.
//!
//! Pluggable keymaps (vim, emacs, standard), pluggable documents
//! (file, buffer, read-only), pluggable commands (via CommandRegistry).

pub mod buffer;
pub mod change_event;
pub mod clipboard;
pub mod command;
pub mod cursor;
pub mod decoration;
pub mod diagnostic;
pub mod diff;
mod diff_compute;
pub mod diff_position;
#[cfg(test)]
mod diff_position_tests;
#[cfg(test)]
mod diff_tests;
pub mod document;
pub mod editor;
pub mod editor_api;
mod editor_impl;
pub mod editor_ops;
pub mod fold;
pub mod highlight;
pub mod keymap;
pub mod keymaps;
pub mod mark;
pub mod motion;
mod motion_resolve;
pub mod selection;
pub mod shared_buffer;
#[cfg(test)]
mod shared_buffer_tests;
pub mod undo;
pub mod viewport;
mod word_motion;
pub mod wrap;

#[cfg(test)]
mod buffer_tests;
#[cfg(test)]
mod decoration_tests;
#[cfg(test)]
mod editor_tests;
#[cfg(test)]
mod mark_tests;
#[cfg(test)]
mod undo_tests;
#[cfg(test)]
mod viewport_tests;
