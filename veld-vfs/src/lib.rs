//! veld-vfs — virtual filesystem abstraction.
//!
//! Pluggable filesystem trait for file trees, editors, and storage.
//! Implementations: LocalVfs, S3Vfs, MemoryVfs, GitVfs (provided by apps).

mod entry;
mod error;
mod traits;

pub use entry::{EntryKind, VfsEntry};
pub use error::VfsError;
pub use traits::{Vfs, VfsVisitor};
