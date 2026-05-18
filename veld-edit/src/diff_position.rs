//! DiffPosition — maps cursor between diff view and normal editor view.

use crate::cursor::Cursor;
use crate::diff::{DiffLine, DiffModel};

/// Map a diff display line index to a position in the new file.
/// Returns None if the line is a removed line (doesn't exist in new file).
pub fn diff_line_to_new_position(model: &DiffModel, hunk_idx: usize, line_in_hunk: usize) -> Option<Cursor> {
    let hunk = model.hunks().get(hunk_idx)?;
    let lines = hunk.lines();
    if line_in_hunk >= lines.len() {
        return None;
    }
    let mut new_line = hunk.new_start();
    for (i, dl) in lines.iter().enumerate() {
        if i == line_in_hunk {
            return match dl {
                DiffLine::Context(_) | DiffLine::Added(_) => Some(Cursor::new(new_line, 0)),
                DiffLine::Removed(_) => None,
            };
        }
        match dl {
            DiffLine::Context(_) | DiffLine::Added(_) => {
                new_line += 1;
            }
            DiffLine::Removed(_) => {}
        }
    }
    None
}

/// Map a diff display line index to a position in the old file.
/// Returns None if the line is an added line (doesn't exist in old file).
pub fn diff_line_to_old_position(model: &DiffModel, hunk_idx: usize, line_in_hunk: usize) -> Option<Cursor> {
    let hunk = model.hunks().get(hunk_idx)?;
    let lines = hunk.lines();
    if line_in_hunk >= lines.len() {
        return None;
    }
    let mut old_line = hunk.old_start();
    for (i, dl) in lines.iter().enumerate() {
        if i == line_in_hunk {
            return match dl {
                DiffLine::Context(_) | DiffLine::Removed(_) => Some(Cursor::new(old_line, 0)),
                DiffLine::Added(_) => None,
            };
        }
        match dl {
            DiffLine::Context(_) | DiffLine::Removed(_) => {
                old_line += 1;
            }
            DiffLine::Added(_) => {}
        }
    }
    None
}

/// Find which hunk and line-in-hunk corresponds to a given new file line.
/// Returns (hunk_idx, line_in_hunk) or None if line is not in any hunk.
pub fn new_position_to_diff_line(model: &DiffModel, file_line: usize) -> Option<(usize, usize)> {
    for (hi, hunk) in model.hunks().iter().enumerate() {
        let mut new_line = hunk.new_start();
        for (li, dl) in hunk.lines().iter().enumerate() {
            match dl {
                DiffLine::Context(_) | DiffLine::Added(_) => {
                    if new_line == file_line {
                        return Some((hi, li));
                    }
                    new_line += 1;
                }
                DiffLine::Removed(_) => {}
            }
        }
    }
    None
}
