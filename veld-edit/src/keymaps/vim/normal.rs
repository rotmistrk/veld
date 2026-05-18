//! Normal mode key dispatch.

use veld_core::event::{KeyCode, KeyEvent};

use crate::editor_ops::EditorOps;
use crate::keymap::{CommandLineState, KeyResult};
use crate::motion::{Direction, Motion};

use super::{FindDir, Pending, VimMode};

/// Result of dispatching a normal-mode key.
pub struct NormalResult {
    pub mode: VimMode,
    pub result: KeyResult,
    pub pending: Option<Pending>,
    pub last_find: Option<(char, FindDir)>,
}

impl NormalResult {
    fn consumed(mode: VimMode) -> Self {
        Self {
            mode,
            result: KeyResult::Consumed,
            pending: None,
            last_find: None,
        }
    }

    fn with_pending(pending: Pending) -> Self {
        Self {
            mode: VimMode::Normal,
            result: KeyResult::Consumed,
            pending: Some(pending),
            last_find: None,
        }
    }

    fn ignored() -> Self {
        Self {
            mode: VimMode::Normal,
            result: KeyResult::Ignored,
            pending: None,
            last_find: None,
        }
    }
}

/// Resolve a char to a motion (for operator+motion combos).
pub fn char_to_motion(ch: char, ctrl: bool) -> Option<Motion> {
    if ctrl {
        return match ch {
            'f' => Some(Motion::PageDown),
            'b' => Some(Motion::PageUp),
            'd' => Some(Motion::HalfPageDown),
            'u' => Some(Motion::HalfPageUp),
            _ => None,
        };
    }
    match ch {
        'h' => Some(Motion::Left),
        'j' => Some(Motion::Down),
        'k' => Some(Motion::Up),
        'l' => Some(Motion::Right),
        'w' => Some(Motion::WordForward),
        'b' => Some(Motion::WordBackward),
        'e' => Some(Motion::WordEnd),
        '0' => Some(Motion::LineStart),
        '$' => Some(Motion::LineEnd),
        '^' => Some(Motion::FirstNonBlank),
        'G' => Some(Motion::FileEnd),
        '{' => Some(Motion::ParagraphBackward),
        '}' => Some(Motion::ParagraphForward),
        '%' => Some(Motion::MatchingBracket),
        _ => None,
    }
}

/// Handle a key in normal mode (no pending operator).
pub fn handle(key: &KeyEvent, editor: &mut dyn EditorOps, last_find: &Option<(char, FindDir)>) -> NormalResult {
    if key.modifiers().ctrl() {
        return handle_ctrl(key, editor);
    }

    let ch = match key.code() {
        KeyCode::Char(c) => c,
        KeyCode::Esc => return NormalResult::consumed(VimMode::Normal),
        _ => return NormalResult::ignored(),
    };

    if let Some(r) = handle_motion_char(ch, editor) {
        return r;
    }
    if let Some(r) = handle_insert_entry(ch, editor) {
        return r;
    }
    if let Some(r) = handle_operator_char(ch, editor) {
        return r;
    }
    handle_misc_char(ch, editor, last_find)
}

fn handle_ctrl(key: &KeyEvent, editor: &mut dyn EditorOps) -> NormalResult {
    match key.code() {
        KeyCode::Char('f') => {
            editor.move_cursor(&Motion::PageDown);
            NormalResult::consumed(VimMode::Normal)
        }
        KeyCode::Char('b') => {
            editor.move_cursor(&Motion::PageUp);
            NormalResult::consumed(VimMode::Normal)
        }
        KeyCode::Char('d') => {
            editor.move_cursor(&Motion::HalfPageDown);
            NormalResult::consumed(VimMode::Normal)
        }
        KeyCode::Char('u') => {
            editor.move_cursor(&Motion::HalfPageUp);
            NormalResult::consumed(VimMode::Normal)
        }
        KeyCode::Char('r') => {
            editor.redo();
            NormalResult::consumed(VimMode::Normal)
        }
        _ => NormalResult::ignored(),
    }
}

fn handle_motion_char(ch: char, editor: &mut dyn EditorOps) -> Option<NormalResult> {
    match ch {
        'h' | 'j' | 'k' | 'l' | 'w' | 'b' | 'e' | '0' | '$' | '^' | 'G' | '{' | '}' | '%' => {
            if let Some(m) = char_to_motion(ch, false) {
                editor.move_cursor(&m);
            }
            Some(NormalResult::consumed(VimMode::Normal))
        }
        _ => None,
    }
}

fn handle_insert_entry(ch: char, editor: &mut dyn EditorOps) -> Option<NormalResult> {
    match ch {
        'i' => Some(NormalResult::consumed(VimMode::Insert)),
        'a' => {
            editor.move_cursor(&Motion::Right);
            Some(NormalResult::consumed(VimMode::Insert))
        }
        'I' => {
            editor.move_cursor(&Motion::FirstNonBlank);
            Some(NormalResult::consumed(VimMode::Insert))
        }
        'A' => {
            editor.move_cursor(&Motion::LineEnd);
            Some(NormalResult::consumed(VimMode::Insert))
        }
        'o' => {
            editor.move_cursor(&Motion::LineEnd);
            editor.newline();
            Some(NormalResult::consumed(VimMode::Insert))
        }
        'O' => {
            editor.move_cursor(&Motion::LineStart);
            editor.newline();
            editor.move_cursor(&Motion::Up);
            Some(NormalResult::consumed(VimMode::Insert))
        }
        _ => None,
    }
}

fn handle_operator_char(ch: char, editor: &mut dyn EditorOps) -> Option<NormalResult> {
    match ch {
        'v' => Some(NormalResult::consumed(VimMode::Visual)),
        'V' => {
            editor.select_line();
            Some(NormalResult::consumed(VimMode::VisualLine))
        }
        'd' => Some(NormalResult::with_pending(Pending::Operator('d'))),
        'c' => Some(NormalResult::with_pending(Pending::Operator('c'))),
        'y' => Some(NormalResult::with_pending(Pending::Operator('y'))),
        '>' => Some(NormalResult::with_pending(Pending::Operator('>'))),
        '<' => Some(NormalResult::with_pending(Pending::Operator('<'))),
        'D' => {
            editor.delete(&Motion::LineEnd);
            Some(NormalResult::consumed(VimMode::Normal))
        }
        'C' => {
            editor.delete(&Motion::LineEnd);
            Some(NormalResult::consumed(VimMode::Insert))
        }
        'x' => {
            editor.delete(&Motion::Right);
            Some(NormalResult::consumed(VimMode::Normal))
        }
        'r' => Some(NormalResult::with_pending(Pending::Replace)),
        _ => None,
    }
}

fn open_cmd_line(prefix: &str) -> NormalResult {
    NormalResult {
        mode: VimMode::Normal,
        result: KeyResult::OpenCommandLine(CommandLineState::new(prefix, "")),
        pending: None,
        last_find: None,
    }
}

fn handle_misc_char(ch: char, editor: &mut dyn EditorOps, last_find: &Option<(char, FindDir)>) -> NormalResult {
    match ch {
        'p' | 'P' | '~' | '.' => NormalResult::consumed(VimMode::Normal),
        'u' => {
            editor.undo();
            NormalResult::consumed(VimMode::Normal)
        }
        'J' => {
            editor.move_cursor(&Motion::LineEnd);
            editor.delete(&Motion::Right);
            editor.insert_char(' ');
            NormalResult::consumed(VimMode::Normal)
        }
        'n' | 'N' => {
            editor.search_next();
            NormalResult::consumed(VimMode::Normal)
        }
        ':' => open_cmd_line(":"),
        '/' => open_cmd_line("/"),
        '?' => open_cmd_line("?"),
        'f' => NormalResult::with_pending(Pending::Find(FindDir::Forward)),
        'F' => NormalResult::with_pending(Pending::Find(FindDir::Backward)),
        't' => NormalResult::with_pending(Pending::Till(FindDir::Forward)),
        'T' => NormalResult::with_pending(Pending::Till(FindDir::Backward)),
        ';' => handle_repeat_find(editor, last_find, false),
        ',' => handle_repeat_find(editor, last_find, true),
        'g' => NormalResult::with_pending(Pending::G),
        _ => NormalResult::ignored(),
    }
}

fn handle_repeat_find(editor: &mut dyn EditorOps, last_find: &Option<(char, FindDir)>, reverse: bool) -> NormalResult {
    if let Some((ch, dir)) = last_find {
        let (fwd, bwd) = (Direction::Forward, Direction::Backward);
        let motion = match (dir, reverse) {
            (FindDir::Forward, false) | (FindDir::Backward, true) => Motion::FindChar(*ch, fwd),
            (FindDir::Forward, true) | (FindDir::Backward, false) => Motion::FindChar(*ch, bwd),
        };
        editor.move_cursor(&motion);
    }
    NormalResult::consumed(VimMode::Normal)
}
