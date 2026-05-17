use crate::history::History;

/// Simple in-memory history with configurable max size.
pub struct MemoryHistory {
    entries: Vec<String>,
    max_size: usize,
}

impl MemoryHistory {
    pub fn new(max_size: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_size,
        }
    }

    pub fn with_entries(entries: Vec<String>, max_size: usize) -> Self {
        let mut h = Self { entries, max_size };
        h.enforce_limit();
        h
    }

    fn enforce_limit(&mut self) {
        while self.entries.len() > self.max_size {
            self.entries.remove(0);
        }
    }
}

impl History for MemoryHistory {
    fn entries(&self) -> &[String] {
        &self.entries
    }

    fn push(&mut self, entry: String) {
        if let Some(pos) = self.entries.iter().position(|e| *e == entry) {
            self.entries.remove(pos);
        }
        self.entries.push(entry);
        self.enforce_limit();
    }

    fn search(&self, prefix: &str) -> Vec<&str> {
        self.entries
            .iter()
            .rev()
            .filter(|e| e.starts_with(prefix))
            .map(String::as_str)
            .collect()
    }

    fn len(&self) -> usize {
        self.entries.len()
    }

    fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
