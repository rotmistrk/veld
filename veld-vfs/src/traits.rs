//! Vfs trait — the pluggable filesystem interface.

use super::entry::EntryKind;
use super::error::VfsError;

/// Visitor that receives directory entries from Vfs::list().
pub trait VfsVisitor {
    /// Called once per entry.
    fn visit_entry(&mut self, name: &str, kind: EntryKind, size: Option<u64>);
}

/// Virtual filesystem. Implementations: local, S3, memory, git.
pub trait Vfs: Send {
    /// List entries in a directory, calling visitor for each.
    fn list(&self, path: &str, visitor: &mut dyn VfsVisitor) -> Result<(), VfsError>;

    /// Read file contents as bytes.
    fn read(&self, path: &str) -> Result<Vec<u8>, VfsError>;

    /// Read file contents as UTF-8 string.
    fn read_string(&self, path: &str) -> Result<String, VfsError> {
        let bytes = self.read(path)?;
        String::from_utf8(bytes).map_err(|_| VfsError::new(super::error::VfsErrorKind::Io, "invalid UTF-8"))
    }

    /// Write bytes to a file (creates or overwrites).
    fn write(&self, path: &str, data: &[u8]) -> Result<(), VfsError>;

    /// Write a UTF-8 string to a file.
    fn write_string(&self, path: &str, content: &str) -> Result<(), VfsError> {
        self.write(path, content.as_bytes())
    }

    /// Check if a path exists.
    fn exists(&self, path: &str) -> bool;

    /// Check if a path is a directory.
    fn is_dir(&self, path: &str) -> bool;

    /// Check if a path is a file.
    fn is_file(&self, path: &str) -> bool;

    /// Create a directory (and parents if needed).
    fn mkdir(&self, path: &str) -> Result<(), VfsError>;

    /// Remove a file or empty directory.
    fn remove(&self, path: &str) -> Result<(), VfsError>;

    /// Rename/move a path.
    fn rename(&self, from: &str, to: &str) -> Result<(), VfsError>;

    /// Whether this VFS supports write operations.
    fn is_read_only(&self) -> bool {
        false
    }

    /// Root path or display name for this VFS.
    fn root(&self) -> &str;
}
