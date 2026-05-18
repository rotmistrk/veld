//! Keymap — translates key events into editor operations.

use veld_core::event::KeyEvent;

use crate::command::{CmdResult, CommandRegistry, KeymapConfig};
use crate::editor_ops::EditorOps;

/// Result of a key press in the keymap.
#[must_use]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyResult {
    /// Key was consumed, editor state may have changed.
    Consumed,
    /// Key was not handled by this keymap.
    Ignored,
    /// Keymap wants to open the command line.
    OpenCommandLine(CommandLineState),
    /// Keymap wants to quit the editor.
    Quit,
}

/// State for the command line when opened by a keymap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandLineState {
    prompt: String,
    initial_text: String,
}

impl CommandLineState {
    pub fn new(prompt: &str, initial_text: &str) -> Self {
        Self {
            prompt: prompt.to_string(),
            initial_text: initial_text.to_string(),
        }
    }

    pub fn prompt(&self) -> &str {
        &self.prompt
    }

    pub fn initial_text(&self) -> &str {
        &self.initial_text
    }
}

/// Keymap — pluggable key interpretation layer.
pub trait Keymap: Send {
    /// Handle a key event. May call methods on editor.
    fn handle_key(&mut self, key: &KeyEvent, editor: &mut dyn EditorOps, commands: &dyn CommandRegistry) -> KeyResult;

    /// Current mode name for status display.
    fn mode_name(&self) -> &str;

    /// Pending key sequence hint (e.g., "d" waiting for motion in vim).
    fn pending_hint(&self) -> Option<&str> {
        None
    }

    /// Execute a command-line string (e.g., ":w", "M-x save-buffer").
    fn execute_command(&mut self, cmd: &str, editor: &mut dyn EditorOps, commands: &dyn CommandRegistry) -> CmdResult;

    /// Access keymap configuration for runtime modification.
    fn config(&self) -> &dyn KeymapConfig;
    fn config_mut(&mut self) -> &mut dyn KeymapConfig;
}
