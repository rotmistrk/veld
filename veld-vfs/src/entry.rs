//! VfsEntry — a directory entry in the virtual filesystem.

/// Kind of filesystem entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Directory,
    Symlink,
}

/// A single entry returned by Vfs::list().
#[derive(Clone, Debug)]
pub struct VfsEntry {
    name: String,
    kind: EntryKind,
    size: Option<u64>,
}

impl VfsEntry {
    pub fn new(name: &str, kind: EntryKind) -> Self {
        Self {
            name: name.to_string(),
            kind,
            size: None,
        }
    }

    pub fn with_size(mut self, size: u64) -> Self {
        self.size = Some(size);
        self
    }

    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn kind(&self) -> EntryKind {
        self.kind
    }
    pub fn size(&self) -> Option<u64> {
        self.size
    }
    pub fn is_dir(&self) -> bool {
        self.kind == EntryKind::Directory
    }
    pub fn is_file(&self) -> bool {
        self.kind == EntryKind::File
    }
}
