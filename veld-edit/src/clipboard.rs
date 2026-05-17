//! Editor clipboard — non-blocking, size-limited.

use std::sync::Mutex;

/// Clipboard abstraction for the editor. Must never block.
pub trait EditorClipboard: Send + Sync {
    /// Copy text to clipboard (fire-and-forget, never blocks).
    fn copy(&self, text: &str);
    /// Get clipboard content. Returns immediately (cached value or None).
    fn paste_content(&self) -> Option<String>;
    /// Maximum paste size in bytes. Content exceeding this is truncated.
    fn max_paste_size(&self) -> usize {
        1_048_576
    }
}

/// Internal clipboard (no system integration). For testing and fallback.
pub struct InternalClipboard {
    content: Mutex<String>,
    max_size: usize,
}

impl InternalClipboard {
    pub fn new() -> Self {
        Self {
            content: Mutex::new(String::new()),
            max_size: 1_048_576,
        }
    }

    pub fn with_max_size(mut self, max: usize) -> Self {
        self.max_size = max;
        self
    }
}

impl Default for InternalClipboard {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorClipboard for InternalClipboard {
    fn copy(&self, text: &str) {
        if let Ok(mut c) = self.content.lock() {
            c.clear();
            let truncated: String = text.chars().take(self.max_size).collect();
            c.push_str(&truncated);
        }
    }

    fn paste_content(&self) -> Option<String> {
        self.content.lock().ok().and_then(|c| {
            if c.is_empty() {
                None
            } else {
                Some(c.clone())
            }
        })
    }

    fn max_paste_size(&self) -> usize {
        self.max_size
    }
}
