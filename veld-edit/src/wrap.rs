//! Wrap layout — logical↔physical coordinate mapping.

/// Strategy for wrapping long lines.
pub enum WrapStrategy {
    /// No wrapping; lines extend beyond viewport.
    NoWrap,
    /// Wrap at character boundary at the given column width.
    CharWrap(u16),
    /// Wrap at word boundary at the given column width.
    WordWrap(u16),
}

/// Alignment of continuation (wrapped) rows.
pub enum WrapAlign {
    /// Flush left (no indent on continuation).
    Flush,
    /// Fixed indent on continuation rows.
    Indent(u16),
    /// Match the indentation of the logical line.
    MatchIndent,
    /// Hanging indent: first row indented, continuations flush.
    Hanging(u16),
}

/// Maps between logical (line, col) and physical (row, col) coordinates
/// accounting for line wrapping.
pub trait WrapLayout: Send {
    /// Number of physical rows occupied by the given logical line.
    fn physical_rows(&self, line: usize) -> usize;

    /// Convert a logical (line, col) to a physical (row, col).
    fn logical_to_physical(&self, line: usize, col: usize) -> (usize, usize);

    /// Convert a physical (row, col) to a logical (line, col).
    fn physical_to_logical(&self, row: usize, col: usize) -> (usize, usize);

    /// Total number of physical rows across all lines.
    fn total_physical_rows(&self) -> usize;

    /// The first physical row index for the given logical line.
    fn first_row_of_line(&self, line: usize) -> usize;

    /// Invalidate cached layout from the given line onward.
    fn invalidate_from(&mut self, line: usize);
}
