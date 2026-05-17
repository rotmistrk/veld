//! ReadOnly keymap — navigation-only (less-like).

use veld_core::event::{KeyCode, KeyEvent};

use crate::command::{CmdResult, CommandRegistry, KeyBinding, KeymapConfig};
use crate::editor_ops::EditorOps;
use crate::keymap::{CommandLineState, KeyResult, Keymap};
use crate::motion::Motion;

/// Read-only navigation keymap (like `less`).
pub struct ReadOnlyKeymap {
    bindings: ReadOnlyBindings,
}

impl ReadOnlyKeymap {
    pub fn new() -> Self {
        Self {
            bindings: ReadOnlyBindings,
        }
    }
}

impl Default for ReadOnlyKeymap {
    fn default() -> Self {
        Self::new()
    }
}

impl Keymap for ReadOnlyKeymap {
    fn handle_key(&mut self, key: &KeyEvent, editor: &mut dyn EditorOps, _commands: &dyn CommandRegistry) -> KeyResult {
        match key.code() {
            KeyCode::Char('j') | KeyCode::Down => {
                editor.move_cursor(&Motion::Down);
                KeyResult::Consumed
            }
            KeyCode::Char('k') | KeyCode::Up => {
                editor.move_cursor(&Motion::Up);
                KeyResult::Consumed
            }
            KeyCode::Char('h') | KeyCode::Left => {
                editor.move_cursor(&Motion::Left);
                KeyResult::Consumed
            }
            KeyCode::Char('l') | KeyCode::Right => {
                editor.move_cursor(&Motion::Right);
                KeyResult::Consumed
            }
            KeyCode::Char(' ') | KeyCode::PageDown | KeyCode::Char('f') => {
                editor.move_cursor(&Motion::PageDown);
                KeyResult::Consumed
            }
            KeyCode::Char('b') | KeyCode::PageUp => {
                editor.move_cursor(&Motion::PageUp);
                KeyResult::Consumed
            }
            KeyCode::Char('g') | KeyCode::Home => {
                editor.move_cursor(&Motion::FileStart);
                KeyResult::Consumed
            }
            KeyCode::Char('G') | KeyCode::End => {
                editor.move_cursor(&Motion::FileEnd);
                KeyResult::Consumed
            }
            KeyCode::Char('/') => KeyResult::OpenCommandLine(CommandLineState::new("/", "")),
            KeyCode::Char('n') => {
                editor.search_next();
                KeyResult::Consumed
            }
            KeyCode::Char('N') => {
                editor.search_next();
                KeyResult::Consumed
            }
            KeyCode::Char('q') => KeyResult::Quit,
            _ => KeyResult::Ignored,
        }
    }

    fn mode_name(&self) -> &str {
        "VIEW"
    }

    fn execute_command(&mut self, cmd: &str, editor: &mut dyn EditorOps, commands: &dyn CommandRegistry) -> CmdResult {
        let trimmed = cmd.trim();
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

/// Empty bindings for read-only keymap (no customization needed).
struct ReadOnlyBindings;

impl KeymapConfig for ReadOnlyBindings {
    fn bind(&mut self, _binding: KeyBinding) {}
    fn unbind(&mut self, _mode: &str, _keys: &str) {}
    fn bindings_for_mode(&self, _mode: &str) -> Vec<&KeyBinding> {
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{Command, CommandRegistry};
    use crate::editor::Editor;
    use crate::editor_ops::EditorOps;
    use veld_core::event::{KeyCode, KeyEvent, KeyMod};

    fn key(ch: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(ch), KeyMod::default())
    }

    struct EmptyRegistry;

    impl CommandRegistry for EmptyRegistry {
        fn find(&self, _name: &str) -> Option<&dyn Command> {
            None
        }
        fn names(&self) -> Vec<&str> {
            vec![]
        }
    }

    fn setup(text: &str) -> (Editor, ReadOnlyKeymap) {
        let editor = Editor::new().with_text(text);
        let keymap = ReadOnlyKeymap::new();
        (editor, keymap)
    }

    fn press(km: &mut ReadOnlyKeymap, ed: &mut Editor, k: KeyEvent) -> KeyResult {
        km.handle_key(&k, ed, &EmptyRegistry)
    }

    #[test]
    fn j_moves_down() {
        let (mut ed, mut km) = setup("line1\nline2\nline3");
        assert_eq!(ed.cursor_line(), 0);
        press(&mut km, &mut ed, key('j'));
        assert_eq!(ed.cursor_line(), 1);
    }

    #[test]
    fn space_pages_down() {
        let (mut ed, mut km) = setup("line1\nline2\nline3");
        let result = press(&mut km, &mut ed, key(' '));
        assert_eq!(result, KeyResult::Consumed);
    }

    #[test]
    fn slash_opens_search() {
        let (mut ed, mut km) = setup("hello");
        let result = press(&mut km, &mut ed, key('/'));
        assert!(matches!(result, KeyResult::OpenCommandLine(_)));
    }

    #[test]
    fn q_quits() {
        let (mut ed, mut km) = setup("hello");
        let result = press(&mut km, &mut ed, key('q'));
        assert_eq!(result, KeyResult::Quit);
    }

    #[test]
    fn chars_ignored() {
        let (mut ed, mut km) = setup("hello");
        let result = press(&mut km, &mut ed, key('x'));
        assert_eq!(result, KeyResult::Ignored);
    }
}
