//! Completion — framework-internal completion candidate.
//!
//! Created by the framework's CompletionCollector visitor. Apps never construct
//! this directly — they pass data through the Completer visitor pattern.

/// A single completion candidate. Constructed only by framework internals.
#[derive(Clone, Debug)]
pub struct Completion {
    text: String,
    display: String,
    detail: Option<String>,
    replace_start: usize,
    replace_end: usize,
}

impl Completion {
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

/// Framework-internal visitor that collects completions into a Vec.
pub struct CompletionCollector {
    items: Vec<Completion>,
}

impl CompletionCollector {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn into_items(self) -> Vec<Completion> {
        self.items
    }
}

impl Default for CompletionCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::completer::CompletionVisitor for CompletionCollector {
    fn visit(&mut self, text: &str, display: &str, detail: Option<&str>, replace_start: usize, replace_end: usize) {
        self.items.push(Completion {
            text: text.to_string(),
            display: display.to_string(),
            detail: detail.map(|d| d.to_string()),
            replace_start,
            replace_end,
        });
    }
}
