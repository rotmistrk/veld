//! Document — abstracts where text lives.

use std::fmt;

/// Error from document operations.
#[derive(Debug)]
pub struct DocError {
    message: String,
}

impl DocError {
    pub fn new(msg: &str) -> Self {
        Self {
            message: msg.to_string(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for DocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

/// Document storage backend. Pluggable — file, buffer, remote, etc.
pub trait Document: Send {
    /// Load content from storage.
    fn load(&mut self) -> Result<String, DocError>;
    /// Save content to storage.
    fn save(&mut self, content: &str) -> Result<(), DocError>;
    /// Whether this document is read-only.
    fn is_read_only(&self) -> bool;
    /// Display path/name for title bar.
    fn path_hint(&self) -> Option<&str>;
    /// Whether content was modified externally since last load.
    fn is_modified_externally(&self) -> bool {
        false
    }
}
