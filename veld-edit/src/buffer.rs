//! TextBuffer — the text storage model.
//!
//! Simple line-based storage for now. Can be replaced with rope later
//! without changing the public API.

/// Text buffer — stores lines of text.
pub struct TextBuffer {
    lines: Vec<String>,
}

impl TextBuffer {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
        }
    }

    pub fn from_text(text: &str) -> Self {
        let lines: Vec<String> = text.lines().map(String::from).collect();
        Self {
            lines: if lines.is_empty() {
                vec![String::new()]
            } else {
                lines
            },
        }
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn line(&self, idx: usize) -> Option<&str> {
        self.lines.get(idx).map(|s| s.as_str())
    }

    pub fn line_len(&self, idx: usize) -> usize {
        self.lines.get(idx).map_or(0, |s| s.len())
    }

    pub fn contents(&self) -> String {
        self.lines.join("\n")
    }

    pub fn insert_char(&mut self, line: usize, col: usize, ch: char) {
        if let Some(l) = self.lines.get_mut(line) {
            let byte_col = char_to_byte(l, col);
            l.insert(byte_col, ch);
        }
    }

    pub fn insert_newline(&mut self, line: usize, col: usize) {
        if let Some(l) = self.lines.get_mut(line) {
            let byte_col = char_to_byte(l, col);
            let rest = l[byte_col..].to_string();
            l.truncate(byte_col);
            self.lines.insert(line + 1, rest);
        }
    }

    pub fn delete_char(&mut self, line: usize, col: usize) {
        if let Some(l) = self.lines.get_mut(line) {
            let byte_col = char_to_byte(l, col);
            if byte_col < l.len() {
                l.remove(byte_col);
            } else if line + 1 < self.lines.len() {
                let next = self.lines.remove(line + 1);
                self.lines[line].push_str(&next);
            }
        }
    }
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self::new()
    }
}

fn char_to_byte(s: &str, char_col: usize) -> usize {
    s.char_indices().nth(char_col).map_or(s.len(), |(i, _)| i)
}
