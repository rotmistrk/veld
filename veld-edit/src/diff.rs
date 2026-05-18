//! Diff model — hunk-based diff with context and operations.

/// Display mode for diffs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffMode {
    Unified,
    SideBySide,
}

/// A single line in a diff hunk.
#[derive(Clone, Debug)]
pub enum DiffLine {
    /// Unchanged context line.
    Context(String),
    /// Added line.
    Added(String),
    /// Removed line.
    Removed(String),
}

/// A contiguous region of changes.
#[derive(Clone, Debug)]
pub struct Hunk {
    old_start: usize,
    pub(crate) old_count: usize,
    new_start: usize,
    pub(crate) new_count: usize,
    lines: Vec<DiffLine>,
}

impl Hunk {
    /// Create a new empty hunk with the given header values.
    pub fn new(old_start: usize, old_count: usize, new_start: usize, new_count: usize) -> Self {
        Self {
            old_start,
            old_count,
            new_start,
            new_count,
            lines: Vec::new(),
        }
    }

    pub fn old_start(&self) -> usize {
        self.old_start
    }

    pub fn old_count(&self) -> usize {
        self.old_count
    }

    pub fn new_start(&self) -> usize {
        self.new_start
    }

    pub fn new_count(&self) -> usize {
        self.new_count
    }

    pub fn lines(&self) -> &[DiffLine] {
        &self.lines
    }

    /// Append a line to this hunk.
    pub fn push_line(&mut self, line: DiffLine) {
        self.lines.push(line);
    }
}

/// Model for navigating and acting on a set of diff hunks.
pub struct DiffModel {
    hunks: Vec<Hunk>,
    context_lines: usize,
    mode: DiffMode,
    current_hunk: usize,
}

impl DiffModel {
    /// Create a new diff model.
    pub fn new(hunks: Vec<Hunk>, context_lines: usize) -> Self {
        Self {
            hunks,
            context_lines,
            mode: DiffMode::Unified,
            current_hunk: 0,
        }
    }

    /// Compute a diff between old and new text.
    pub fn compute(old: &str, new: &str, context_lines: usize) -> Self {
        let hunks = crate::diff_compute::compute_hunks(old, new, context_lines);
        Self::new(hunks, context_lines)
    }

    pub fn hunks(&self) -> &[Hunk] {
        &self.hunks
    }

    pub fn mode(&self) -> DiffMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: DiffMode) {
        self.mode = mode;
    }

    pub fn context_lines(&self) -> usize {
        self.context_lines
    }

    pub fn set_context_lines(&mut self, n: usize) {
        self.context_lines = n;
    }

    pub fn current_hunk(&self) -> usize {
        self.current_hunk
    }

    /// Move to the next hunk.
    pub fn next_hunk(&mut self) {
        if self.current_hunk + 1 < self.hunks.len() {
            self.current_hunk += 1;
        }
    }

    /// Move to the previous hunk.
    pub fn prev_hunk(&mut self) {
        self.current_hunk = self.current_hunk.saturating_sub(1);
    }

    /// Accept (apply) the hunk at the given index, removing it from the model.
    pub fn accept_hunk(&mut self, idx: usize) -> Option<Hunk> {
        if idx < self.hunks.len() {
            let hunk = self.hunks.remove(idx);
            if self.current_hunk >= self.hunks.len() && self.current_hunk > 0 {
                self.current_hunk -= 1;
            }
            Some(hunk)
        } else {
            None
        }
    }

    /// Reject (discard) the hunk at the given index, removing it from the model.
    pub fn reject_hunk(&mut self, idx: usize) -> Option<Hunk> {
        if idx < self.hunks.len() {
            let hunk = self.hunks.remove(idx);
            if self.current_hunk >= self.hunks.len() && self.current_hunk > 0 {
                self.current_hunk -= 1;
            }
            Some(hunk)
        } else {
            None
        }
    }

    /// Total number of hunks.
    pub fn hunk_count(&self) -> usize {
        self.hunks.len()
    }
}
