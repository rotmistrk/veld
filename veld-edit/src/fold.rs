//! Fold model — collapsible regions.

/// A foldable region of lines.
pub struct FoldRegion {
    start_line: usize,
    end_line: usize,
    collapsed: bool,
    placeholder: String,
}

impl FoldRegion {
    /// Create a new expanded fold region.
    pub fn new(start_line: usize, end_line: usize) -> Self {
        Self {
            start_line,
            end_line,
            collapsed: false,
            placeholder: String::from("…"),
        }
    }

    /// Set the placeholder text shown when collapsed.
    pub fn with_placeholder(mut self, text: &str) -> Self {
        self.placeholder = text.to_owned();
        self
    }

    pub fn start_line(&self) -> usize {
        self.start_line
    }

    pub fn end_line(&self) -> usize {
        self.end_line
    }

    pub fn collapsed(&self) -> bool {
        self.collapsed
    }

    pub fn placeholder(&self) -> &str {
        &self.placeholder
    }

    /// Toggle between collapsed and expanded.
    pub fn toggle(&mut self) {
        self.collapsed = !self.collapsed;
    }

    /// Collapse this region.
    pub fn collapse(&mut self) {
        self.collapsed = true;
    }

    /// Expand this region.
    pub fn expand(&mut self) {
        self.collapsed = false;
    }
}
