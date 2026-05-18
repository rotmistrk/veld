//! Vim keymap — modal editing for veld-edit.

pub mod bindings;
pub mod insert;
pub mod normal;
mod operator;
pub mod visual;

#[cfg(test)]
mod tests;

use veld_core::event::{KeyCode, KeyEvent};

use crate::command::{CmdResult, CommandRegistry, KeymapConfig};
use crate::editor_ops::EditorOps;
use crate::keymap::{KeyResult, Keymap};
use crate::motion::{Direction, Motion};

use bindings::VimBindings;
use normal::char_to_motion;

/// Vim editing mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VimMode {
    Normal,
    Insert,
    Visual,
    VisualLine,
}

/// Direction for f/F/t/T find commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindDir {
    Forward,
    Backward,
}

/// Pending state waiting for next key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pending {
    Operator(char),
    Find(FindDir),
    Till(FindDir),
    Replace,
    G,
}

/// Vim keymap state.
pub struct VimKeymap {
    mode: VimMode,
    pending: Option<Pending>,
    pending_count: Option<usize>,
    last_find: Option<(char, FindDir)>,
    register: String,
    bindings: VimBindings,
}

impl VimKeymap {
    pub fn new() -> Self {
        Self {
            mode: VimMode::Normal,
            pending: None,
            pending_count: None,
            last_find: None,
            register: String::new(),
            bindings: VimBindings::new(),
        }
    }

    pub fn mode(&self) -> VimMode {
        self.mode
    }

    fn resolve_pending(&mut self, key: &KeyEvent, editor: &mut dyn EditorOps) -> KeyResult {
        let pending = match self.pending.take() {
            Some(p) => p,
            None => return KeyResult::Ignored,
        };
        match pending {
            Pending::Operator(op) => self.resolve_operator(op, key, editor),
            Pending::Find(dir) => self.resolve_find(key, editor, dir, false),
            Pending::Till(dir) => self.resolve_find(key, editor, dir, true),
            Pending::Replace => {
                if let KeyCode::Char(ch) = key.code() {
                    editor.delete(&Motion::Right);
                    editor.insert_char(ch);
                    editor.move_cursor(&Motion::Left);
                }
                KeyResult::Consumed
            }
            Pending::G => {
                if let KeyCode::Char('g') = key.code() {
                    editor.move_cursor(&Motion::FileStart);
                }
                KeyResult::Consumed
            }
        }
    }

    fn resolve_find(&mut self, key: &KeyEvent, editor: &mut dyn EditorOps, dir: FindDir, till: bool) -> KeyResult {
        if let KeyCode::Char(ch) = key.code() {
            let direction = match dir {
                FindDir::Forward => Direction::Forward,
                FindDir::Backward => Direction::Backward,
            };
            let motion = if till {
                Motion::TillChar(ch, direction)
            } else {
                Motion::FindChar(ch, direction)
            };
            self.last_find = Some((ch, dir));
            editor.move_cursor(&motion);
        }
        KeyResult::Consumed
    }

    fn resolve_operator(&mut self, op: char, key: &KeyEvent, editor: &mut dyn EditorOps) -> KeyResult {
        let ch = match key.code() {
            KeyCode::Char(c) => c,
            _ => return KeyResult::Consumed,
        };
        if ch == op {
            operator::resolve_line(op, &mut self.mode, &mut self.register, editor);
        } else if let Some(motion) = operator::motion_for_operator(ch, key.modifiers().ctrl(), &mut self.pending_count)
        {
            operator::resolve_motion(op, motion, &mut self.mode, &mut self.register, editor);
        }
        KeyResult::Consumed
    }

    fn handle_normal_mode(&mut self, key: &KeyEvent, editor: &mut dyn EditorOps) -> KeyResult {
        let result = normal::handle(key, editor, &self.last_find);
        self.mode = result.mode;
        if let Some(p) = result.pending {
            self.pending = Some(p);
        }
        if let Some(lf) = result.last_find {
            self.last_find = Some(lf);
        }
        if !key.modifiers().ctrl()
            && !self.register.is_empty()
            && matches!(key.code(), KeyCode::Char('p') | KeyCode::Char('P'))
        {
            editor.paste(&self.register.clone());
        }
        if result.result == KeyResult::Consumed {
            if let Some(count) = self.pending_count.take() {
                if let KeyCode::Char(ch) = key.code() {
                    if let Some(m) = char_to_motion(ch, key.modifiers().ctrl()) {
                        if count > 1 {
                            editor.move_cursor(&Motion::Repeat(Box::new(m), count - 1));
                        }
                    }
                }
            }
        }
        self.pending_count = None;
        result.result
    }
}

impl Default for VimKeymap {
    fn default() -> Self {
        Self::new()
    }
}

impl Keymap for VimKeymap {
    fn handle_key(&mut self, key: &KeyEvent, editor: &mut dyn EditorOps, _commands: &dyn CommandRegistry) -> KeyResult {
        if self.mode != VimMode::Insert && self.pending.is_none() {
            if let KeyCode::Char(ch) = key.code() {
                if ch.is_ascii_digit() && (ch != '0' || self.pending_count.is_some()) {
                    let d = ch as usize - '0' as usize;
                    let count = self.pending_count.unwrap_or(0) * 10 + d;
                    self.pending_count = Some(count);
                    return KeyResult::Consumed;
                }
            }
        }
        if self.pending.is_some() {
            return self.resolve_pending(key, editor);
        }
        match self.mode {
            VimMode::Normal => self.handle_normal_mode(key, editor),
            VimMode::Insert => {
                let (mode, result) = insert::handle(key, editor);
                self.mode = mode;
                result
            }
            VimMode::Visual | VimMode::VisualLine => {
                let (mode, result) = visual::handle(key, editor, self.mode);
                self.mode = mode;
                self.pending_count = None;
                result
            }
        }
    }

    fn mode_name(&self) -> &str {
        match self.mode {
            VimMode::Normal => "NORMAL",
            VimMode::Insert => "INSERT",
            VimMode::Visual => "VISUAL",
            VimMode::VisualLine => "V-LINE",
        }
    }

    fn pending_hint(&self) -> Option<&str> {
        match &self.pending {
            Some(Pending::Operator('d')) => Some("d"),
            Some(Pending::Operator('c')) => Some("c"),
            Some(Pending::Operator('y')) => Some("y"),
            Some(Pending::Operator('>')) => Some(">"),
            Some(Pending::Operator('<')) => Some("<"),
            Some(Pending::Find(_)) => Some("f"),
            Some(Pending::Till(_)) => Some("t"),
            Some(Pending::Replace) => Some("r"),
            Some(Pending::G) => Some("g"),
            _ => None,
        }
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
