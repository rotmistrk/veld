//! Insert mode key dispatch.

use veld_core::event::{KeyCode, KeyEvent};

use crate::editor_ops::EditorOps;
use crate::keymap::KeyResult;
use crate::motion::Motion;

use super::VimMode;

/// Handle a key in insert mode. Returns the new mode and key result.
pub fn handle(key: &KeyEvent, editor: &mut dyn EditorOps) -> (VimMode, KeyResult) {
    match key.code() {
        KeyCode::Esc => {
            editor.move_cursor(&Motion::Left);
            (VimMode::Normal, KeyResult::Consumed)
        }
        KeyCode::Char(ch) if key.modifiers().ctrl() => handle_ctrl_char(ch, editor),
        KeyCode::Char(ch) => {
            editor.insert_char(ch);
            (VimMode::Insert, KeyResult::Consumed)
        }
        _ => handle_special_key(key, editor),
    }
}

fn handle_ctrl_char(ch: char, editor: &mut dyn EditorOps) -> (VimMode, KeyResult) {
    match ch {
        'w' => {
            editor.delete(&Motion::WordBackward);
            (VimMode::Insert, KeyResult::Consumed)
        }
        'u' => {
            editor.delete(&Motion::LineStart);
            (VimMode::Insert, KeyResult::Consumed)
        }
        _ => (VimMode::Insert, KeyResult::Ignored),
    }
}

fn handle_special_key(key: &KeyEvent, editor: &mut dyn EditorOps) -> (VimMode, KeyResult) {
    match key.code() {
        KeyCode::Enter => {
            editor.newline();
            (VimMode::Insert, KeyResult::Consumed)
        }
        KeyCode::Backspace => {
            editor.delete(&Motion::Left);
            (VimMode::Insert, KeyResult::Consumed)
        }
        KeyCode::Delete => {
            editor.delete(&Motion::Right);
            (VimMode::Insert, KeyResult::Consumed)
        }
        KeyCode::Left => {
            editor.move_cursor(&Motion::Left);
            (VimMode::Insert, KeyResult::Consumed)
        }
        KeyCode::Right => {
            editor.move_cursor(&Motion::Right);
            (VimMode::Insert, KeyResult::Consumed)
        }
        KeyCode::Up => {
            editor.move_cursor(&Motion::Up);
            (VimMode::Insert, KeyResult::Consumed)
        }
        KeyCode::Down => {
            editor.move_cursor(&Motion::Down);
            (VimMode::Insert, KeyResult::Consumed)
        }
        KeyCode::Tab => {
            editor.insert_char('\t');
            (VimMode::Insert, KeyResult::Consumed)
        }
        _ => (VimMode::Insert, KeyResult::Ignored),
    }
}
