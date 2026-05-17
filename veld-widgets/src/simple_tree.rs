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
        // Stack tracks whether each depth level's most recent ancestor is expanded.
        // A node at depth D is visible if all ancestors at depths 0..D are expanded.
        let mut expand_stack: Vec<bool> = Vec::new();
        for (i, node) in self.all_nodes.iter().enumerate() {
            let d = node.depth() as usize;
            // Trim stack to current depth
            expand_stack.truncate(d);
            // Visible if all ancestors are expanded (stack is all true)
            let visible = expand_stack.iter().all(|&e| e);
            if visible {
                self.visible.push(i);
            }
            // Push this node's expand state for its children
            expand_stack.push(node.expanded());
        }
    }

    fn all_index(&self, visible_index: usize) -> usize {
        self.visible[visible_index]
    }
}

impl TreeItemSource for SimpleTree {
    fn len(&self) -> usize {
        self.visible.len()
    }

    fn node(&self, index: usize) -> &TreeNode {
        &self.all_nodes[self.all_index(index)]
    }

    fn node_mut(&mut self, index: usize) -> &mut TreeNode {
        let ai = self.all_index(index);
        &mut self.all_nodes[ai]
    }

    fn toggle(&mut self, index: usize) -> bool {
        let ai = self.all_index(index);
        if !self.all_nodes[ai].has_children() {
            return false;
        }
        let new_state = !self.all_nodes[ai].expanded();
        self.all_nodes[ai].set_expanded(new_state);
        self.rebuild_visible();
        true
    }

    fn expand(&mut self, index: usize) -> bool {
        let ai = self.all_index(index);
        if !self.all_nodes[ai].has_children() || self.all_nodes[ai].expanded() {
            return false;
        }
        self.all_nodes[ai].set_expanded(true);
        self.rebuild_visible();
        true
    }

    fn collapse(&mut self, index: usize) -> bool {
        let ai = self.all_index(index);
        if !self.all_nodes[ai].has_children() || !self.all_nodes[ai].expanded() {
            return false;
        }
        self.all_nodes[ai].set_expanded(false);
        self.rebuild_visible();
        true
    }

    fn parent_of(&self, index: usize) -> Option<usize> {
        let node_depth = self.node(index).depth();
        if node_depth == 0 {
            return None;
        }
        (0..index).rev().find(|&i| self.node(i).depth() == node_depth - 1)
    }
}
