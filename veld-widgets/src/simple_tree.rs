//! SimpleTree — in-memory TreeItemSource backed by TreeNode list.

use crate::tree_item_source::TreeItemSource;
use crate::tree_node::TreeNode;

/// Simple in-memory tree stored as a flat DFS list.
/// Visible indices are recomputed on expand/collapse.
pub struct SimpleTree {
    all_nodes: Vec<TreeNode>,
    visible: Vec<usize>,
}

impl SimpleTree {
    pub fn new(nodes: Vec<TreeNode>) -> Self {
        let mut tree = Self {
            all_nodes: nodes,
            visible: Vec::new(),
        };
        tree.rebuild_visible();
        tree
    }

    fn rebuild_visible(&mut self) {
        self.visible.clear();
        let mut expand_stack: Vec<bool> = Vec::new();
        for (i, node) in self.all_nodes.iter().enumerate() {
            let d = node.depth() as usize;
            expand_stack.truncate(d);
            let vis = expand_stack.iter().all(|&e| e);
            if vis {
                self.visible.push(i);
            }
            expand_stack.push(node.expanded());
        }
    }

    fn all_index(&self, visible_index: usize) -> usize {
        self.visible[visible_index]
    }
}

impl TreeItemSource for SimpleTree {
    fn visible_count(&self) -> usize {
        self.visible.len()
    }

    fn label(&self, index: usize) -> &str {
        self.all_nodes[self.all_index(index)].label()
    }

    fn depth(&self, index: usize) -> usize {
        self.all_nodes[self.all_index(index)].depth() as usize
    }

    fn is_expandable(&self, index: usize) -> bool {
        self.all_nodes[self.all_index(index)].has_children()
    }

    fn is_expanded(&self, index: usize) -> bool {
        self.all_nodes[self.all_index(index)].expanded()
    }

    fn toggle(&mut self, index: usize) {
        let ai = self.all_index(index);
        if self.all_nodes[ai].has_children() {
            let new_state = !self.all_nodes[ai].expanded();
            self.all_nodes[ai].set_expanded(new_state);
            self.rebuild_visible();
        }
    }

    fn expand(&mut self, index: usize) {
        let ai = self.all_index(index);
        if self.all_nodes[ai].has_children() && !self.all_nodes[ai].expanded() {
            self.all_nodes[ai].set_expanded(true);
            self.rebuild_visible();
        }
    }

    fn collapse(&mut self, index: usize) {
        let ai = self.all_index(index);
        if self.all_nodes[ai].has_children() && self.all_nodes[ai].expanded() {
            self.all_nodes[ai].set_expanded(false);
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
