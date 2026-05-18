//! FileTreeData — VFS-backed TreeItemSource for file trees.

use veld_vfs::{EntryKind, Vfs};

use crate::tree_item_source::TreeItemSource;

struct FileNode {
    name: String,
    path: String,
    depth: usize,
    is_dir: bool,
    expanded: bool,
    loaded: bool,
}

/// Filesystem tree data source backed by a Vfs implementation.
/// Lazily loads directory contents on expand.
pub struct FileTreeData {
    vfs: Box<dyn Vfs>,
    nodes: Vec<FileNode>,
    visible: Vec<usize>,
}

impl FileTreeData {
    pub fn new(vfs: Box<dyn Vfs>) -> Self {
        let root = vfs.root().to_string();
        let mut data = Self {
            vfs,
            nodes: Vec::new(),
            visible: Vec::new(),
        };
        data.load_root(&root);
        data.rebuild_visible();
        data
    }

    /// Path of the node at visible index.
    pub fn path(&self, index: usize) -> &str {
        &self.nodes[self.visible[index]].path
    }

    /// Whether the node at visible index is a directory.
    pub fn is_dir(&self, index: usize) -> bool {
        self.nodes[self.visible[index]].is_dir
    }

    fn load_root(&mut self, root: &str) {
        if let Ok(entries) = self.vfs.list(root) {
            let mut dirs: Vec<_> = entries.iter().filter(|e| e.is_dir()).collect();
            let mut files: Vec<_> = entries.iter().filter(|e| !e.is_dir()).collect();
            dirs.sort_by(|a, b| a.name().cmp(b.name()));
            files.sort_by(|a, b| a.name().cmp(b.name()));
            for entry in dirs.iter().chain(files.iter()) {
                let path = format!("{}/{}", root, entry.name());
                self.nodes.push(FileNode {
                    name: entry.name().to_string(),
                    path,
                    depth: 0,
                    is_dir: entry.kind() == EntryKind::Directory,
                    expanded: false,
                    loaded: false,
                });
            }
        }
    }

    fn load_children(&mut self, node_idx: usize) {
        if self.nodes[node_idx].loaded {
            return;
        }
        self.nodes[node_idx].loaded = true;
        let path = self.nodes[node_idx].path.clone();
        let depth = self.nodes[node_idx].depth + 1;
        if let Ok(entries) = self.vfs.list(&path) {
            let mut dirs: Vec<_> = entries.iter().filter(|e| e.is_dir()).cloned().collect();
            let mut files: Vec<_> = entries.iter().filter(|e| !e.is_dir()).cloned().collect();
            dirs.sort_by(|a, b| a.name().cmp(b.name()));
            files.sort_by(|a, b| a.name().cmp(b.name()));
            let insert_at = node_idx + 1;
            for (offset, entry) in dirs.iter().chain(files.iter()).enumerate() {
                let child_path = format!("{}/{}", path, entry.name());
                self.nodes.insert(
                    insert_at + offset,
                    FileNode {
                        name: entry.name().to_string(),
                        path: child_path,
                        depth,
                        is_dir: entry.kind() == EntryKind::Directory,
                        expanded: false,
                        loaded: false,
                    },
                );
            }
        }
    }

    fn rebuild_visible(&mut self) {
        self.visible.clear();
        let mut expand_stack: Vec<bool> = Vec::new();
        for i in 0..self.nodes.len() {
            let d = self.nodes[i].depth;
            expand_stack.truncate(d);
            let vis = expand_stack.iter().all(|&e| e);
            if vis {
                self.visible.push(i);
            }
            expand_stack.push(self.nodes[i].expanded);
        }
    }
}

impl TreeItemSource for FileTreeData {
    fn visible_count(&self) -> usize {
        self.visible.len()
    }

    fn label(&self, index: usize) -> &str {
        &self.nodes[self.visible[index]].name
    }

    fn depth(&self, index: usize) -> usize {
        self.nodes[self.visible[index]].depth
    }

    fn is_expandable(&self, index: usize) -> bool {
        self.nodes[self.visible[index]].is_dir
    }

    fn is_expanded(&self, index: usize) -> bool {
        self.nodes[self.visible[index]].expanded
    }

    fn toggle(&mut self, index: usize) {
        let ni = self.visible[index];
        if !self.nodes[ni].is_dir {
            return;
        }
        if self.nodes[ni].expanded {
            self.nodes[ni].expanded = false;
        } else {
            self.load_children(ni);
            self.nodes[ni].expanded = true;
        }
        self.rebuild_visible();
    }

    fn expand(&mut self, index: usize) {
        let ni = self.visible[index];
        if self.nodes[ni].is_dir && !self.nodes[ni].expanded {
            self.load_children(ni);
            self.nodes[ni].expanded = true;
            self.rebuild_visible();
        }
    }

    fn collapse(&mut self, index: usize) {
        let ni = self.visible[index];
        if self.nodes[ni].is_dir && self.nodes[ni].expanded {
            self.nodes[ni].expanded = false;
            self.rebuild_visible();
        }
    }

    fn parent_of(&self, index: usize) -> Option<usize> {
        let d = self.depth(index);
        if d == 0 {
            return None;
        }
        (0..index).rev().find(|&i| self.depth(i) == d - 1)
    }
}
