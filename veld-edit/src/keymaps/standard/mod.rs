//! Standard keymap — IDE-style editing (VS Code, IntelliJ, Sublime).

pub mod bindings;

#[cfg(test)]
mod tests;

use veld_core::event::{KeyCode, KeyEvent};

use crate::command::{CmdResult, CommandRegistry, KeymapConfig};
use crate::editor_ops::EditorOps;
use crate::keymap::{CommandLineState, KeyResult, Keymap};
use crate::motion::Motion;

use bindings::StandardBindings;

/// Standard IDE-style keymap.
pub struct StandardKeymap {
    bindings: StandardBindings,
    clipboard: String,
}

impl StandardKeymap {
    pub fn new() -> Self {
        Self {
            bindings: StandardBindings::new(),
            clipboard: String::new(),
        }
    }

    fn motion_for_key(key: &KeyEvent) -> Option<Motion> {
        let ctrl = key.modifiers().ctrl();
        match key.code() {
            KeyCode::Left if ctrl => Some(Motion::WordBackward),
            KeyCode::Right if ctrl => Some(Motion::WordForward),
            KeyCode::Home if ctrl => Some(Motion::FileStart),
            KeyCode::End if ctrl => Some(Motion::FileEnd),
            KeyCode::Left => Some(Motion::Left),
            KeyCode::Right => Some(Motion::Right),
            KeyCode::Up => Some(Motion::Up),
            KeyCode::Down => Some(Motion::Down),
            KeyCode::Home => Some(Motion::LineStart),
            KeyCode::End => Some(Motion::LineEnd),
            KeyCode::PageUp => Some(Motion::PageUp),
            KeyCode::PageDown => Some(Motion::PageDown),
            _ => None,
        }
    }
}

impl Default for StandardKeymap {
    fn default() -> Self {
        Self::new()
    }
}

impl Keymap for StandardKeymap {
    fn handle_key(&mut self, key: &KeyEvent, editor: &mut dyn EditorOps, _commands: &dyn CommandRegistry) -> KeyResult {
        let ctrl = key.modifiers().ctrl();
        let shift = key.modifiers().shift();

        // Movement keys (with shift = select)
        if let Some(motion) = Self::motion_for_key(key) {
            if shift {
                editor.select(&motion);
            } else {
                editor.move_cursor(&motion);
            }
            return KeyResult::Consumed;
        }

        // Ctrl shortcuts
        if ctrl {
            return self.handle_ctrl(key, editor, shift);
        }

        match key.code() {
            KeyCode::Char(ch) => {
                editor.insert_char(ch);
                KeyResult::Consumed
            }
            KeyCode::Enter => {
                editor.newline();
                KeyResult::Consumed
            }
            KeyCode::Backspace => {
                editor.delete(&Motion::Left);
                KeyResult::Consumed
            }
            KeyCode::Delete => {
                editor.delete(&Motion::Right);
                KeyResult::Consumed
            }
            KeyCode::Tab if shift => {
                editor.dedent();
                KeyResult::Consumed
            }
            KeyCode::Tab => {
                editor.indent();
                KeyResult::Consumed
            }
            KeyCode::BackTab => {
                editor.dedent();
                KeyResult::Consumed
            }
            KeyCode::Esc => {
                editor.clear_selection();
                KeyResult::Consumed
            }
            _ => KeyResult::Ignored,
        }
    }

    fn mode_name(&self) -> &str {
        ""
    }

    fn execute_command(&mut self, cmd: &str, editor: &mut dyn EditorOps, commands: &dyn CommandRegistry) -> CmdResult {
        let trimmed = cmd.trim();
        // Try parsing as line number for goto
        if let Ok(line) = trimmed.parse::<usize>() {
            let target = if line > 0 {
                line - 1
            } else {
                0
            };
            editor.move_cursor(&Motion::Line(target));
            return CmdResult::Ok;
        }
        let (name, args) = match trimmed.split_once(' ') {
            Some((n, a)) => (n, a),
            None => (trimmed, ""),
        };
        match commands.find(name) {
            Some(command) => command.execute(args, editor),
            None => CmdResult::Error(format!("unknown command: {name}")),
        }
    }

    fn config(&self) -> &dyn KeymapConfig {
        &self.bindings
    }

    fn config_mut(&mut self) -> &mut dyn KeymapConfig {
        &mut self.bindings
    }
}

impl StandardKeymap {
    fn handle_ctrl(&mut self, key: &KeyEvent, editor: &mut dyn EditorOps, shift: bool) -> KeyResult {
        match key.code() {
            KeyCode::Char('a') => {
                editor.select_all();
                KeyResult::Consumed
            }
            KeyCode::Char('c') => {
                self.clipboard = editor.copy();
                KeyResult::Consumed
            }
            KeyCode::Char('x') => {
                self.clipboard = editor.cut();
                KeyResult::Consumed
            }
            KeyCode::Char('v') => {
                if !self.clipboard.is_empty() {
                    editor.paste(&self.clipboard.clone());
                }
                KeyResult::Consumed
            }
            KeyCode::Char('z') if shift => {
                editor.redo();
                KeyResult::Consumed
            }
            KeyCode::Char('z') => {
                editor.undo();
                KeyResult::Consumed
            }
            KeyCode::Char('y') => {
                editor.redo();
                KeyResult::Consumed
            }
            KeyCode::Char('s') => {
                let _ = editor.save();
                KeyResult::Consumed
            }
            KeyCode::Char('d') => {
                editor.select_line();
                let text = editor.copy();
                editor.clear_selection();
                editor.move_cursor(&Motion::LineEnd);
                editor.newline();
                editor.insert_text(&text);
                KeyResult::Consumed
            }
            KeyCode::Char('k') if shift => {
                editor.select_line();
                editor.delete_selection();
                KeyResult::Consumed
            }
            KeyCode::Char('/') => {
                editor.toggle_comment();
                KeyResult::Consumed
            }
            KeyCode::Char('f') => KeyResult::OpenCommandLine(CommandLineState::new("Search: ", "")),
            KeyCode::Char('h') => KeyResult::OpenCommandLine(CommandLineState::new("Replace: ", "")),
            KeyCode::Char('g') => KeyResult::OpenCommandLine(CommandLineState::new("Go to line: ", "")),
            KeyCode::Char('p') => KeyResult::OpenCommandLine(CommandLineState::new("", "")),
            _ => KeyResult::Ignored,
        }
    }
}
