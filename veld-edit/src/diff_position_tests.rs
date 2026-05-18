//! Tests for diff position mapping.

use crate::diff::DiffModel;
use crate::diff_position::{diff_line_to_new_position, diff_line_to_old_position, new_position_to_diff_line};

#[test]
fn context_line_maps_to_both() {
    let model = DiffModel::compute("a\nb\nc\n", "a\nX\nc\n", 1);
    let hunk = &model.hunks()[0];
    // Find a context line
    let ctx_idx = hunk
        .lines()
        .iter()
        .position(|l| matches!(l, crate::diff::DiffLine::Context(_)));
    assert!(ctx_idx.is_some(), "expected at least one context line");
    let idx = ctx_idx.unwrap();
    let new_pos = diff_line_to_new_position(&model, 0, idx);
    assert!(new_pos.is_some(), "context line should map to new file");
    let old_pos = diff_line_to_old_position(&model, 0, idx);
    assert!(old_pos.is_some(), "context line should map to old file");
}

#[test]
fn removed_line_no_new_position() {
    let model = DiffModel::compute("a\nb\nc\n", "a\nc\n", 1);
    let hunk = &model.hunks()[0];
    // Find the removed line index
    let removed_idx = hunk
        .lines()
        .iter()
        .position(|l| matches!(l, crate::diff::DiffLine::Removed(_)));
    if let Some(idx) = removed_idx {
        let pos = diff_line_to_new_position(&model, 0, idx);
        assert!(pos.is_none(), "removed line should not map to new file");
    }
}

#[test]
fn added_line_no_old_position() {
    let model = DiffModel::compute("a\nc\n", "a\nb\nc\n", 1);
    let hunk = &model.hunks()[0];
    let added_idx = hunk
        .lines()
        .iter()
        .position(|l| matches!(l, crate::diff::DiffLine::Added(_)));
    if let Some(idx) = added_idx {
        let pos = diff_line_to_old_position(&model, 0, idx);
        assert!(pos.is_none(), "added line should not map to old file");
    }
}

#[test]
fn new_position_to_diff_roundtrip() {
    let model = DiffModel::compute("a\nb\nc\n", "a\nX\nc\n", 1);
    // Find which diff line corresponds to new file line 1 (the "X")
    let result = new_position_to_diff_line(&model, 1);
    assert!(result.is_some(), "new line 1 should be in a hunk");
    let (hi, li) = result.unwrap();
    let pos = diff_line_to_new_position(&model, hi, li);
    assert_eq!(pos.unwrap().line(), 1);
}
