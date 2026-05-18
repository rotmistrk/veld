//! Vim operator resolution (d, c, y, >, <).

use crate::editor_ops::EditorOps;
use crate::motion::Motion;

use super::normal::char_to_motion;
use super::VimMode;

/// Resolve a line-wise operator (dd, cc, yy, >>, <<).
pub(super) fn resolve_line(op: char, mode: &mut VimMode, register: &mut String, editor: &mut dyn EditorOps) {
    match op {
        'd' => {
            editor.move_cursor(&Motion::LineStart);
            if editor.cursor_line() + 1 < editor.line_count() {
                editor.select_line();
                *register = editor.cut();
                editor.delete(&Motion::Right);
            } else {
                editor.select_line();
                *register = editor.cut();
            }
        }
        'c' => {
            editor.move_cursor(&Motion::LineStart);
            editor.select_line();
            *register = editor.cut();
            *mode = VimMode::Insert;
        }
        'y' => {
            editor.select_line();
            *register = editor.copy();
            editor.clear_selection();
        }
        '>' => editor.indent(),
        '<' => editor.dedent(),
        _ => {}
    }
}

/// Resolve an operator+motion combination.
pub(super) fn resolve_motion(
    op: char,
    motion: Motion,
    mode: &mut VimMode,
    register: &mut String,
    editor: &mut dyn EditorOps,
) {
    match op {
        'd' => {
            editor.select(&motion);
            *register = editor.cut();
        }
        'c' => {
            editor.select(&motion);
            *register = editor.cut();
            *mode = VimMode::Insert;
        }
        'y' => {
            editor.select(&motion);
            *register = editor.copy();
            editor.clear_selection();
        }
        '>' => editor.indent(),
        '<' => editor.dedent(),
        _ => {}
    }
}

/// Parse a char into a motion for operator+motion combos.
pub(super) fn motion_for_operator(ch: char, ctrl: bool, pending_count: &mut Option<usize>) -> Option<Motion> {
    let motion = char_to_motion(ch, ctrl)?;
    let motion = match pending_count.take() {
        Some(n) if n > 1 => Motion::Repeat(Box::new(motion), n),
        _ => motion,
    };
    Some(motion)
}
