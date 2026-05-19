//! FileTreeData — VFS-backed TreeItemSource for file trees.

use veld_vfs::{EntryKind, Vfs, VfsVisitor};

use crate::tree_item_source::TreeItemSource;

struct FileNode {
    name: String,
    path: String,
    depth: usize,
    is_dir: bool,
    expanded: bool,
    loaded: bool,
}

/// Collects VFS entries into a Vec of FileNodes at a given depth.
struct NodeCollector {
    parent_path: String,
    depth: usize,
    dirs: Vec<FileNode>,
    files: Vec<FileNode>,
}

impl NodeCollector {
    fn new(parent_path: &str, depth: usize) -> Self {
        Self {
            parent_path: parent_path.to_string(),
            depth,
            dirs: Vec::new(),
            files: Vec::new(),
        }
    }

    fn into_sorted(mut self) -> Vec<FileNode> {
        self.dirs.sort_by(|a, b| a.name.cmp(&b.name));
        self.files.sort_by(|a, b| a.name.cmp(&b.name));
        self.dirs.extend(self.files);
        self.dirs
    }
}

impl VfsVisitor for NodeCollector {
    fn visit_entry(&mut self, name: &str, kind: EntryKind, _size: Option<u64>) {
        let path = format!("{}/{}", self.parent_path, name);
        let node = FileNode {
            name: name.to_string(),
            path,
            depth: self.depth,
            is_dir: kind == EntryKind::Directory,
            expanded: false,
            loaded: false,
        };
        if kind == EntryKind::Directory {
            self.dirs.push(node);
        } else {
            self.files.push(node);
        }
    }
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
        data.load_dir(&root, 0, 0);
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

    fn load_dir(&mut self, path: &str, depth: usize, insert_at: usize) -> usize {
        let mut collector = NodeCollector::new(path, depth);
        let _ = self.vfs.list(path, &mut collector);
        let nodes = collector.into_sorted();
        let count = nodes.len();
        for (i, node) in nodes.into_iter().enumerate() {
            self.nodes.insert(insert_at + i, node);
        }
        count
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
            if !self.nodes[ni].loaded {
                self.nodes[ni].loaded = true;
                let path = self.nodes[ni].path.clone();
                let depth = self.nodes[ni].depth + 1;
                self.load_dir(&path, depth, ni + 1);
            }
            self.nodes[ni].expanded = true;
        }
        self.rebuild_visible();
    }

    fn expand(&mut self, index: usize) {
        let ni = self.visible[index];
        if self.nodes[ni].is_dir && !self.nodes[ni].expanded {
            if !self.nodes[ni].loaded {
                self.nodes[ni].loaded = true;
                let path = self.nodes[ni].path.clone();
                let depth = self.nodes[ni].depth + 1;
                self.load_dir(&path, depth, ni + 1);
            }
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
