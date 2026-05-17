//! ScrollContent — trait for content rendered line-by-line inside a ScrollView.

/// Content provider for ScrollView. Renders individual lines on demand.
pub trait ScrollContent: Send {
    /// Total number of lines.
    fn line_count(&self) -> usize;
    /// Render a single line as a string.
    fn render_line(&self, index: usize) -> String;
}
