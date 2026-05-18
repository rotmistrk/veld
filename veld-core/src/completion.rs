//! Completion — a single completion candidate.

/// A single completion candidate.
#[derive(Clone, Debug)]
pub struct Completion {
    text: String,
    display: String,
    detail: Option<String>,
    replace_start: usize,
    replace_end: usize,
}

impl Completion {
    pub fn new(text: &str, replace_start: usize, replace_end: usize) -> Self {
        Self {
            text: text.to_string(),
            display: text.to_string(),
            detail: None,
            replace_start,
            replace_end,
        }
    }

    pub fn with_display(mut self, display: &str) -> Self {
        self.display = display.to_string();
        self
    }

    pub fn with_detail(mut self, detail: &str) -> Self {
        self.detail = Some(detail.to_string());
        self
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn display(&self) -> &str {
        &self.display
    }

    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    pub fn replace_start(&self) -> usize {
        self.replace_start
    }

    pub fn replace_end(&self) -> usize {
        self.replace_end
    }
}
