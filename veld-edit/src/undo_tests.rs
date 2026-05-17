use crate::undo::{EditOp, UndoLog};

#[test]
fn record_and_undo() {
    let mut log = UndoLog::new();
    log.record(EditOp::insert(0, 0, "a"));
    let ops = log.undo().unwrap();
    assert_eq!(ops.len(), 1);
}

#[test]
fn redo_after_undo() {
    let mut log = UndoLog::new();
    log.record(EditOp::insert(0, 0, "a"));
    log.undo();
    assert!(log.can_redo());
    let ops = log.redo().unwrap();
    assert_eq!(ops.len(), 1);
}

#[test]
fn new_edit_clears_redo() {
    let mut log = UndoLog::new();
    log.record(EditOp::insert(0, 0, "a"));
    log.undo();
    log.record(EditOp::insert(0, 0, "b"));
    assert!(!log.can_redo());
}

#[test]
fn seal_groups_operations() {
    let mut log = UndoLog::new();
    log.record(EditOp::insert(0, 0, "a"));
    log.record(EditOp::insert(0, 1, "b"));
    log.seal();
    log.record(EditOp::insert(0, 2, "c"));
    // Undo should get only the second group (single "c")
    let ops = log.undo().unwrap();
    assert_eq!(ops.len(), 1);
    // Undo again gets the first group ("a" + "b")
    let ops = log.undo().unwrap();
    assert_eq!(ops.len(), 2);
}

#[test]
fn empty_undo_returns_none() {
    let mut log = UndoLog::new();
    assert!(log.undo().is_none());
}
