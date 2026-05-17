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
    let ctrl = key.modifiers().ctrl();

    if ctrl {
        match key.code() {
            KeyCode::Char('f') => {
                editor.move_cursor(&Motion::PageDown);
                return NormalResult::consumed(VimMode::Normal);
            }
            KeyCode::Char('b') => {
                editor.move_cursor(&Motion::PageUp);
                return NormalResult::consumed(VimMode::Normal);
            }
            KeyCode::Char('d') => {
                editor.move_cursor(&Motion::HalfPageDown);
                return NormalResult::consumed(VimMode::Normal);
            }
            KeyCode::Char('u') => {
                editor.move_cursor(&Motion::HalfPageUp);
                return NormalResult::consumed(VimMode::Normal);
            }
            KeyCode::Char('r') => {
                editor.redo();
                return NormalResult::consumed(VimMode::Normal);
            }
            _ => {}
        }
        return NormalResult {
            mode: VimMode::Normal,
            result: KeyResult::Ignored,
            pending: None,
            last_find: None,
        };
    }

    let ch = match key.code() {
        KeyCode::Char(c) => c,
        KeyCode::Esc => return NormalResult::consumed(VimMode::Normal),
        _ => {
            return NormalResult {
                mode: VimMode::Normal,
                result: KeyResult::Ignored,
                pending: None,
                last_find: None,
            }
        }
    };

    match ch {
        'h' | 'j' | 'k' | 'l' | 'w' | 'b' | 'e' | '0' | '$' | '^' | 'G' | '{' | '}' | '%' => {
            if let Some(m) = char_to_motion(ch, false) {
                editor.move_cursor(&m);
            }
            NormalResult::consumed(VimMode::Normal)
        }
        'i' => NormalResult::consumed(VimMode::Insert),
        'a' => {
            editor.move_cursor(&Motion::Right);
            NormalResult::consumed(VimMode::Insert)
        }
        'I' => {
            editor.move_cursor(&Motion::FirstNonBlank);
            NormalResult::consumed(VimMode::Insert)
        }
        'A' => {
            editor.move_cursor(&Motion::LineEnd);
            NormalResult::consumed(VimMode::Insert)
        }
        'o' => {
            editor.move_cursor(&Motion::LineEnd);
            editor.newline();
            NormalResult::consumed(VimMode::Insert)
        }
        'O' => {
            editor.move_cursor(&Motion::LineStart);
            editor.newline();
            editor.move_cursor(&Motion::Up);
            NormalResult::consumed(VimMode::Insert)
        }
        'v' => NormalResult::consumed(VimMode::Visual),
        'V' => {
            editor.select_line();
            NormalResult::consumed(VimMode::VisualLine)
        }
        'd' => NormalResult::with_pending(Pending::Operator('d')),
        'c' => NormalResult::with_pending(Pending::Operator('c')),
        'y' => NormalResult::with_pending(Pending::Operator('y')),
        '>' => NormalResult::with_pending(Pending::Operator('>')),
        '<' => NormalResult::with_pending(Pending::Operator('<')),
        'D' => {
            editor.delete(&Motion::LineEnd);
            NormalResult::consumed(VimMode::Normal)
        }
        'C' => {
            editor.delete(&Motion::LineEnd);
            NormalResult::consumed(VimMode::Insert)
        }
        'x' => {
            editor.delete(&Motion::Right);
            NormalResult::consumed(VimMode::Normal)
        }
        'r' => NormalResult::with_pending(Pending::Replace),
        'p' => {
            // Paste after — handled at VimKeymap level with register
            NormalResult::consumed(VimMode::Normal)
        }
        'P' => NormalResult::consumed(VimMode::Normal),
        'u' => {
            editor.undo();
            NormalResult::consumed(VimMode::Normal)
        }
        'J' => {
            // Join lines: move to end, delete the newline
            editor.move_cursor(&Motion::LineEnd);
            editor.delete(&Motion::Right);
            // Insert a space
            editor.insert_char(' ');
            NormalResult::consumed(VimMode::Normal)
        }
        '~' => {
            // Toggle case of char under cursor
            NormalResult::consumed(VimMode::Normal)
        }
        'n' => {
            editor.search_next();
            NormalResult::consumed(VimMode::Normal)
        }
        'N' => {
            // search_next in reverse — not directly supported, just call search_next
            editor.search_next();
            NormalResult::consumed(VimMode::Normal)
        }
        ':' => NormalResult {
            mode: VimMode::Normal,
            result: KeyResult::OpenCommandLine(CommandLineState::new(":", "")),
            pending: None,
            last_find: None,
        },
        '/' => NormalResult {
            mode: VimMode::Normal,
            result: KeyResult::OpenCommandLine(CommandLineState::new("/", "")),
            pending: None,
            last_find: None,
        },
        '?' => NormalResult {
            mode: VimMode::Normal,
            result: KeyResult::OpenCommandLine(CommandLineState::new("?", "")),
            pending: None,
            last_find: None,
        },
        'f' => NormalResult::with_pending(Pending::Find(FindDir::Forward)),
        'F' => NormalResult::with_pending(Pending::Find(FindDir::Backward)),
        't' => NormalResult::with_pending(Pending::Till(FindDir::Forward)),
        'T' => NormalResult::with_pending(Pending::Till(FindDir::Backward)),
        ';' => {
            if let Some((ch, dir)) = last_find {
                let motion = match dir {
                    FindDir::Forward => Motion::FindChar(*ch, Direction::Forward),
                    FindDir::Backward => Motion::FindChar(*ch, Direction::Backward),
                };
                editor.move_cursor(&motion);
            }
            NormalResult::consumed(VimMode::Normal)
        }
        ',' => {
            if let Some((ch, dir)) = last_find {
                let motion = match dir {
                    FindDir::Forward => Motion::FindChar(*ch, Direction::Backward),
                    FindDir::Backward => Motion::FindChar(*ch, Direction::Forward),
                };
                editor.move_cursor(&motion);
            }
            NormalResult::consumed(VimMode::Normal)
        }
        'g' => NormalResult::with_pending(Pending::G),
        '.' => NormalResult::consumed(VimMode::Normal), // dot-repeat handled at VimKeymap level
        _ => NormalResult {
            mode: VimMode::Normal,
            result: KeyResult::Ignored,
            pending: None,
            last_find: None,
        },
    }
}
