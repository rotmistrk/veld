//! Visual mode key dispatch.

use veld_core::event::{KeyCode, KeyEvent};

use crate::editor_ops::EditorOps;
use crate::keymap::KeyResult;
use crate::motion::Motion;

use super::normal::char_to_motion;
use super::VimMode;

/// Handle a key in visual mode. Returns the new mode and key result.
pub fn handle(key: &KeyEvent, editor: &mut dyn EditorOps, mode: VimMode) -> (VimMode, KeyResult) {
    let ctrl = key.modifiers().ctrl();

    if ctrl {
        return handle_ctrl(key, editor, mode);
    }

    let ch = match key.code() {
        KeyCode::Char(c) => c,
        KeyCode::Esc => {
            editor.clear_selection();
            return (VimMode::Normal, KeyResult::Consumed);
        }
        _ => return (mode, KeyResult::Ignored),
    };

    handle_char(ch, editor, mode)
}

fn handle_ctrl(key: &KeyEvent, editor: &mut dyn EditorOps, mode: VimMode) -> (VimMode, KeyResult) {
    let motion = match key.code() {
        KeyCode::Char('f') => Some(Motion::PageDown),
        KeyCode::Char('b') => Some(Motion::PageUp),
        KeyCode::Char('d') => Some(Motion::HalfPageDown),
        KeyCode::Char('u') => Some(Motion::HalfPageUp),
        _ => None,
    };
    if let Some(m) = motion {
        editor.select(&m);
        return (mode, KeyResult::Consumed);
    }
    (mode, KeyResult::Ignored)
}

fn handle_char(ch: char, editor: &mut dyn EditorOps, mode: VimMode) -> (VimMode, KeyResult) {
    match ch {
        'h' | 'j' | 'k' | 'l' | 'w' | 'b' | 'e' | '0' | '$' | '^' | 'G' | '{' | '}' | '%' => {
            if let Some(m) = char_to_motion(ch, false) {
                editor.select(&m);
            }
            (mode, KeyResult::Consumed)
        }
        'd' | 'x' | 'c' | 's' | 'y' | '>' | '<' => handle_visual_action(ch, editor),
        'v' if mode == VimMode::Visual => {
            editor.clear_selection();
            (VimMode::Normal, KeyResult::Consumed)
        }
        'v' => (VimMode::Visual, KeyResult::Consumed),
        'V' if mode == VimMode::VisualLine => {
            editor.clear_selection();
            (VimMode::Normal, KeyResult::Consumed)
        }
        'V' => {
            editor.select_line();
            (VimMode::VisualLine, KeyResult::Consumed)
        }
        _ => (mode, KeyResult::Ignored),
    }
}

fn handle_visual_action(ch: char, editor: &mut dyn EditorOps) -> (VimMode, KeyResult) {
    match ch {
        'd' | 'x' => {
            editor.delete_selection();
            (VimMode::Normal, KeyResult::Consumed)
        }
        'c' | 's' => {
            editor.delete_selection();
            (VimMode::Insert, KeyResult::Consumed)
        }
        'y' => {
            editor.copy();
            editor.clear_selection();
            (VimMode::Normal, KeyResult::Consumed)
        }
        '>' => {
            editor.indent();
            editor.clear_selection();
            (VimMode::Normal, KeyResult::Consumed)
        }
        _ => {
            editor.dedent();
            editor.clear_selection();
            (VimMode::Normal, KeyResult::Consumed)
        }
    }
}
