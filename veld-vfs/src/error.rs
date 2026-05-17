//! VfsError — filesystem operation errors.

use std::fmt;

/// Error from VFS operations.
#[derive(Debug)]
pub struct VfsError {
    kind: VfsErrorKind,
    message: String,
}

/// Category of VFS error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VfsErrorKind {
    NotFound,
    PermissionDenied,
    AlreadyExists,
    NotADirectory,
    NotAFile,
    Io,
    Unsupported,
}

impl VfsError {
    pub fn new(kind: VfsErrorKind, msg: &str) -> Self {
        Self {
            kind,
            message: msg.to_string(),
        }
    }

    pub fn not_found(path: &str) -> Self {
        Self::new(VfsErrorKind::NotFound, &format!("not found: {path}"))
    }

    pub fn kind(&self) -> VfsErrorKind {
        self.kind
    }
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for VfsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.message)
    }
}
