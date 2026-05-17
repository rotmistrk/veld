//! Undo/redo log.

/// A single undoable edit operation.
#[derive(Clone, Debug)]
pub enum EditOp {
    Insert { line: usize, col: usize, text: String },
    Delete { line: usize, col: usize, text: String },
}

impl EditOp {
    pub fn insert(line: usize, col: usize, text: &str) -> Self {
        Self::Insert {
            line,
            col,
            text: text.to_string(),
        }
    }

    pub fn delete(line: usize, col: usize, text: &str) -> Self {
        Self::Delete {
            line,
            col,
            text: text.to_string(),
        }
    }
}

/// Undo log with redo support.
pub struct UndoLog {
    undo_stack: Vec<Vec<EditOp>>,
    redo_stack: Vec<Vec<EditOp>>,
    current_group: Vec<EditOp>,
}

impl UndoLog {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            current_group: Vec::new(),
        }
    }

    /// Record an operation in the current group.
    pub fn record(&mut self, op: EditOp) {
        self.current_group.push(op);
        self.redo_stack.clear();
    }

    /// Seal the current group (e.g., on cursor move or mode change).
    pub fn seal(&mut self) {
        if !self.current_group.is_empty() {
            let group = std::mem::take(&mut self.current_group);
            self.undo_stack.push(group);
        }
    }

    /// Pop the last undo group. Returns ops to reverse.
    pub fn undo(&mut self) -> Option<Vec<EditOp>> {
        self.seal();
        let group = self.undo_stack.pop()?;
        self.redo_stack.push(group.clone());
        Some(group)
    }

    /// Pop the last redo group. Returns ops to re-apply.
    pub fn redo(&mut self) -> Option<Vec<EditOp>> {
        let group = self.redo_stack.pop()?;
        self.undo_stack.push(group.clone());
        Some(group)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty() || !self.current_group.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

impl Default for UndoLog {
    fn default() -> Self {
        Self::new()
    }
}
