//! Tests for DiffModel computation.

use crate::diff::{DiffLine, DiffModel};

#[test]
fn identical_texts_no_hunks() {
    let model = DiffModel::compute("hello\nworld\n", "hello\nworld\n", 3);
    assert_eq!(model.hunk_count(), 0);
}

#[test]
fn single_line_added() {
    let model = DiffModel::compute("a\nb\n", "a\nb\nc\n", 3);
    assert_eq!(model.hunk_count(), 1);
    let hunk = &model.hunks()[0];
    let added: Vec<_> = hunk
        .lines()
        .iter()
        .filter(|l| matches!(l, DiffLine::Added(_)))
        .collect();
    assert_eq!(added.len(), 1);
    if let DiffLine::Added(s) = &added[0] {
        assert_eq!(s, "c");
    }
}

#[test]
fn single_line_removed() {
    let model = DiffModel::compute("a\nb\nc\n", "a\nc\n", 3);
    assert_eq!(model.hunk_count(), 1);
    let hunk = &model.hunks()[0];
    let removed: Vec<_> = hunk
        .lines()
        .iter()
        .filter(|l| matches!(l, DiffLine::Removed(_)))
        .collect();
    assert_eq!(removed.len(), 1);
    if let DiffLine::Removed(s) = &removed[0] {
        assert_eq!(s, "b");
    }
}

#[test]
fn line_changed() {
    let model = DiffModel::compute("hello\nworld\n", "hello\nearth\n", 3);
    assert_eq!(model.hunk_count(), 1);
    let hunk = &model.hunks()[0];
    let removed: Vec<_> = hunk
        .lines()
        .iter()
        .filter(|l| matches!(l, DiffLine::Removed(_)))
        .collect();
    let added: Vec<_> = hunk
        .lines()
        .iter()
        .filter(|l| matches!(l, DiffLine::Added(_)))
        .collect();
    assert_eq!(removed.len(), 1);
    assert_eq!(added.len(), 1);
}

#[test]
fn multiple_hunks_separated() {
    let old = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\n";
    let new = "a\nX\nc\nd\ne\nf\ng\nh\nY\nj\n";
    let model = DiffModel::compute(old, new, 1);
    // Two changes far apart with context=1 should produce 2 hunks
    assert!(model.hunk_count() >= 2, "got {} hunks", model.hunk_count());
}

#[test]
fn context_lines_included() {
    let old = "a\nb\nc\nd\ne\n";
    let new = "a\nb\nX\nd\ne\n";
    let model = DiffModel::compute(old, new, 2);
    assert_eq!(model.hunk_count(), 1);
    let hunk = &model.hunks()[0];
    let ctx: Vec<_> = hunk
        .lines()
        .iter()
        .filter(|l| matches!(l, DiffLine::Context(_)))
        .collect();
    // Should have context lines around the change
    assert!(ctx.len() >= 2, "expected context lines, got {}", ctx.len());
}

#[test]
fn empty_old_all_added() {
    let model = DiffModel::compute("", "a\nb\nc\n", 3);
    assert_eq!(model.hunk_count(), 1);
    let added: Vec<_> = model.hunks()[0]
        .lines()
        .iter()
        .filter(|l| matches!(l, DiffLine::Added(_)))
        .collect();
    assert_eq!(added.len(), 3);
}

#[test]
fn empty_new_all_removed() {
    let model = DiffModel::compute("a\nb\nc\n", "", 3);
    assert_eq!(model.hunk_count(), 1);
    let removed: Vec<_> = model.hunks()[0]
        .lines()
        .iter()
        .filter(|l| matches!(l, DiffLine::Removed(_)))
        .collect();
    assert_eq!(removed.len(), 3);
}

#[test]
fn navigation_next_prev() {
    let old = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\n";
    let new = "a\nX\nc\nd\ne\nf\ng\nh\nY\nj\n";
    let mut model = DiffModel::compute(old, new, 0);
    assert_eq!(model.current_hunk(), 0);
    model.next_hunk();
    assert_eq!(model.current_hunk(), 1);
    model.next_hunk();
    assert_eq!(model.current_hunk(), 1); // stays at last
    model.prev_hunk();
    assert_eq!(model.current_hunk(), 0);
    model.prev_hunk();
    assert_eq!(model.current_hunk(), 0); // stays at first
}

#[test]
fn accept_hunk_removes_it() {
    let old = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\n";
    let new = "a\nX\nc\nd\ne\nf\ng\nh\nY\nj\n";
    let mut model = DiffModel::compute(old, new, 0);
    let count = model.hunk_count();
    let accepted = model.accept_hunk(0);
    assert!(accepted.is_some());
    assert_eq!(model.hunk_count(), count - 1);
}
