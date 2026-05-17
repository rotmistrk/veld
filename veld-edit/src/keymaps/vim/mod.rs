//! Vim keymap — modal editing for veld-edit.

pub mod bindings;
pub mod insert;
pub mod normal;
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
            Pending::Find(dir) => {
                if let KeyCode::Char(ch) = key.code() {
                    let motion = Motion::FindChar(
                        ch,
                        match dir {
                            FindDir::Forward => Direction::Forward,
                            FindDir::Backward => Direction::Backward,
                        },
                    );
                    self.last_find = Some((ch, dir));
                    editor.move_cursor(&motion);
                }
                KeyResult::Consumed
            }
            Pending::Till(dir) => {
                if let KeyCode::Char(ch) = key.code() {
                    let motion = Motion::TillChar(
                        ch,
                        match dir {
                            FindDir::Forward => Direction::Forward,
                            FindDir::Backward => Direction::Backward,
                        },
                    );
                    self.last_find = Some((ch, dir));
                    editor.move_cursor(&motion);
                }
                KeyResult::Consumed
            }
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

    fn resolve_operator(&mut self, op: char, key: &KeyEvent, editor: &mut dyn EditorOps) -> KeyResult {
        let ch = match key.code() {
            KeyCode::Char(c) => c,
            _ => return KeyResult::Consumed,
        };

        // dd, cc, yy, >>, << — line-wise
        if ch == op {
            match op {
                'd' => {
                    // Delete entire line: go to start, delete to start of next line
                    editor.move_cursor(&Motion::LineStart);
                    if editor.cursor_line() + 1 < editor.line_count() {
                        // Delete from line start through the newline
                        editor.select_line();
                        let text = editor.cut();
                        self.register = text;
                        // Delete the newline
                        editor.delete(&Motion::Right);
                    } else {
                        // Last line: select and cut
                        editor.select_line();
                        let text = editor.cut();
                        self.register = text;
                    }
                }
                'c' => {
                    editor.move_cursor(&Motion::LineStart);
                    editor.select_line();
                    let text = editor.cut();
                    self.register = text;
                    self.mode = VimMode::Insert;
                }
                'y' => {
                    editor.select_line();
                    let text = editor.copy();
                    self.register = text;
                    editor.clear_selection();
                }
                '>' => editor.indent(),
                '<' => editor.dedent(),
                _ => {}
            }
            return KeyResult::Consumed;
        }

        // operator + motion
        let motion = match char_to_motion(ch, key.modifiers().ctrl()) {
            Some(m) => m,
            None => return KeyResult::Consumed,
        };

        let motion = self.apply_count(motion);

        match op {
            'd' => {
                editor.select(&motion);
                let text = editor.cut();
                self.register = text;
            }
            'c' => {
                editor.select(&motion);
                let text = editor.cut();
                self.register = text;
                self.mode = VimMode::Insert;
            }
            'y' => {
                editor.select(&motion);
                let text = editor.copy();
                self.register = text;
                editor.clear_selection();
            }
            '>' => editor.indent(),
            '<' => editor.dedent(),
            _ => {}
        }
        KeyResult::Consumed
    }

    fn apply_count(&mut self, motion: Motion) -> Motion {
        match self.pending_count.take() {
            Some(n) if n > 1 => Motion::Repeat(Box::new(motion), n),
            _ => motion,
        }
    }
}

impl Default for VimKeymap {
    fn default() -> Self {
        Self::new()
    }
}

impl Keymap for VimKeymap {
    fn handle_key(&mut self, key: &KeyEvent, editor: &mut dyn EditorOps, _commands: &dyn CommandRegistry) -> KeyResult {
        // Count prefix (digits in normal/visual, not in insert)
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

        // Resolve pending (operator waiting for motion, find char, etc.)
        if self.pending.is_some() {
            return self.resolve_pending(key, editor);
        }

        match self.mode {
            VimMode::Normal => {
                let result = normal::handle(key, editor, &self.last_find);
                self.mode = result.mode;
                if let Some(p) = result.pending {
                    self.pending = Some(p);
                }
                if let Some(lf) = result.last_find {
                    self.last_find = Some(lf);
                }
                // Handle paste (p/P) with register
                if let KeyCode::Char('p') = key.code() {
                    if !key.modifiers().ctrl() && !self.register.is_empty() {
                        editor.paste(&self.register.clone());
                    }
                }
                if let KeyCode::Char('P') = key.code() {
                    if !key.modifiers().ctrl() && !self.register.is_empty() {
                        editor.paste(&self.register.clone());
                    }
                }
                // Apply count to simple motions
                if result.result == KeyResult::Consumed && self.pending_count.is_some() {
                    if let KeyCode::Char(ch) = key.code() {
                        if let Some(m) = char_to_motion(ch, key.modifiers().ctrl()) {
                            let count = self.pending_count.take().unwrap_or(1);
                            if count > 1 {
                                // Already moved once in handle, move count-1 more
                                let repeat = Motion::Repeat(Box::new(m), count - 1);
                                editor.move_cursor(&repeat);
                            }
                        }
                    }
                }
                self.pending_count = None;
                result.result
            }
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
