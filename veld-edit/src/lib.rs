//! veld-edit — keymap-agnostic text editor engine.
//!
//! Pluggable keymaps (vim, emacs, standard), pluggable documents
//! (file, buffer, read-only), pluggable commands (via CommandRegistry).

pub mod buffer;
pub mod command;
pub mod cursor;
pub mod document;
pub mod editor;
pub mod editor_ops;
pub mod highlight;
pub mod keymap;
pub mod motion;
pub mod selection;
pub mod undo;

#[cfg(test)]
mod buffer_tests;
#[cfg(test)]
mod undo_tests;
