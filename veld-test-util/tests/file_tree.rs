//! Integration tests for FileTreeData (VFS-backed TreeItemSource).

use veld_vfs::{EntryKind, Vfs, VfsError, VfsVisitor};
use veld_widgets::{FileTreeData, TreeItemSource};

/// In-memory VFS for testing.
struct MemVfs {
    entries: Vec<(&'static str, Vec<(&'static str, EntryKind)>)>,
}

impl MemVfs {
    fn new(entries: Vec<(&'static str, Vec<(&'static str, EntryKind)>)>) -> Self {
        Self { entries }
    }
}

impl Vfs for MemVfs {
    fn list(&self, path: &str, visitor: &mut dyn VfsVisitor) -> Result<(), VfsError> {
        for (dir, children) in &self.entries {
            if *dir == path {
                for (name, kind) in children {
                    visitor.visit_entry(name, *kind, None);
                }
                return Ok(());
            }
        }
        Ok(())
    }
    fn read(&self, _path: &str) -> Result<Vec<u8>, VfsError> {
        Ok(Vec::new())
    }
    fn write(&self, _path: &str, _data: &[u8]) -> Result<(), VfsError> {
        Ok(())
    }
    fn exists(&self, _path: &str) -> bool {
        false
    }
    fn is_dir(&self, _path: &str) -> bool {
        false
    }
    fn is_file(&self, _path: &str) -> bool {
        false
    }
    fn mkdir(&self, _path: &str) -> Result<(), VfsError> {
        Ok(())
    }
    fn remove(&self, _path: &str) -> Result<(), VfsError> {
        Ok(())
    }
    fn rename(&self, _from: &str, _to: &str) -> Result<(), VfsError> {
        Ok(())
    }
    fn root(&self) -> &str {
        "/project"
    }
}

fn test_vfs() -> Box<dyn Vfs> {
    Box::new(MemVfs::new(vec![
        (
            "/project",
            vec![
                ("src", EntryKind::Directory),
                ("README.md", EntryKind::File),
                ("Cargo.toml", EntryKind::File),
            ],
        ),
        (
            "/project/src",
            vec![("main.rs", EntryKind::File), ("lib.rs", EntryKind::File)],
        ),
    ]))
}

#[test]
fn file_tree_lists_root() {
    let tree = FileTreeData::new(test_vfs());
    assert_eq!(tree.visible_count(), 3);
    // Dirs first, then files sorted
    assert_eq!(tree.label(0), "src");
    assert_eq!(tree.label(1), "Cargo.toml");
    assert_eq!(tree.label(2), "README.md");
}

#[test]
fn file_tree_expand_shows_children() {
    let mut tree = FileTreeData::new(test_vfs());
    assert!(tree.is_expandable(0));
    assert!(!tree.is_expanded(0));
    tree.expand(0);
    assert!(tree.is_expanded(0));
    assert_eq!(tree.visible_count(), 5);
    assert_eq!(tree.label(1), "lib.rs");
    assert_eq!(tree.label(2), "main.rs");
    assert_eq!(tree.depth(1), 1);
}

#[test]
fn file_tree_collapse_hides_children() {
    let mut tree = FileTreeData::new(test_vfs());
    tree.expand(0);
    assert_eq!(tree.visible_count(), 5);
    tree.collapse(0);
    assert_eq!(tree.visible_count(), 3);
    assert!(!tree.is_expanded(0));
}

#[test]
fn file_tree_toggle() {
    let mut tree = FileTreeData::new(test_vfs());
    tree.toggle(0);
    assert!(tree.is_expanded(0));
    tree.toggle(0);
    assert!(!tree.is_expanded(0));
}

#[test]
fn file_tree_parent_of() {
    let mut tree = FileTreeData::new(test_vfs());
    tree.expand(0);
    // index 1 and 2 are children of index 0
    assert_eq!(tree.parent_of(1), Some(0));
    assert_eq!(tree.parent_of(2), Some(0));
    assert_eq!(tree.parent_of(0), None);
}

#[test]
fn file_tree_path_accessor() {
    let tree = FileTreeData::new(test_vfs());
    assert_eq!(tree.path(0), "/project/src");
    assert_eq!(tree.path(1), "/project/Cargo.toml");
}
