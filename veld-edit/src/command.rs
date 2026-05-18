//! Command registry and keymap configuration — pluggable extension points.

use crate::editor_ops::EditorOps;

/// Result of executing a command.
#[must_use]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CmdResult {
    Ok,
    Message(String),
    Error(String),
    Quit,
}

/// A registered command.
pub trait Command: Send {
    /// Command name (e.g., "write", "quit", "goto-line").
    fn name(&self) -> &str;
    /// Short aliases (e.g., "w" for "write").
    fn aliases(&self) -> &[&str] {
        &[]
    }
    /// Execute with args. Editor is available for mutations.
    fn execute(&self, args: &str, editor: &mut dyn EditorOps) -> CmdResult;
    /// Description for help/completion.
    fn description(&self) -> &str {
        ""
    }
}

/// Registry of available commands. Apps populate this.
pub trait CommandRegistry: Send {
    /// Look up command by name or alias.
    fn find(&self, name: &str) -> Option<&dyn Command>;
    /// All registered command names (for completion).
    fn names(&self) -> Vec<&str>;
}

/// Key binding specification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBinding {
    mode: String,
    keys: String,
    command: String,
    args: String,
}

impl KeyBinding {
    pub fn new(mode: &str, keys: &str, command: &str, args: &str) -> Self {
        Self {
            mode: mode.to_string(),
            keys: keys.to_string(),
            command: command.to_string(),
            args: args.to_string(),
        }
    }

    pub fn mode(&self) -> &str {
        &self.mode
    }

    pub fn keys(&self) -> &str {
        &self.keys
    }

    pub fn command(&self) -> &str {
        &self.command
    }

    pub fn args(&self) -> &str {
        &self.args
    }
}

/// Keymap configuration — apps add/remove/override bindings.
pub trait KeymapConfig: Send {
    /// Add or override a binding.
    fn bind(&mut self, binding: KeyBinding);
    /// Remove a binding by mode + keys.
    fn unbind(&mut self, mode: &str, keys: &str);
    /// All bindings for a mode.
    fn bindings_for_mode(&self, mode: &str) -> Vec<&KeyBinding>;
}
