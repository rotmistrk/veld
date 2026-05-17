use crate::tree_node::TreeNode;
use crate::tree_table_source::TreeTableSource;

/// In-memory tree table: tree nodes + extra column data per node.
pub struct SimpleTreeTable {
    all_nodes: Vec<TreeNode>,
    cells: Vec<Vec<String>>,
    visible: Vec<usize>,
    extra_cols: usize,
}

impl SimpleTreeTable {
    pub fn new(nodes: Vec<TreeNode>, cells: Vec<Vec<String>>, extra_cols: usize) -> Self {
        let mut table = Self {
            all_nodes: nodes,
            cells,
            visible: Vec::new(),
            extra_cols,
        };
        table.rebuild_visible();
        table
    }

    fn rebuild_visible(&mut self) {
        self.visible.clear();
        let mut expand_stack: Vec<bool> = Vec::new();
        for (i, node) in self.all_nodes.iter().enumerate() {
            let d = node.depth() as usize;
            expand_stack.truncate(d);
            let visible = expand_stack.iter().all(|&e| e);
            if visible {
                self.visible.push(i);
            }
            expand_stack.push(node.expanded());
        }
    }

    fn all_index(&self, visible_index: usize) -> usize {
        self.visible[visible_index]
    }
}

impl TreeTableSource for SimpleTreeTable {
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

    fn extra_column_count(&self) -> usize {
        self.extra_cols
    }

    fn cell(&self, row: usize, col: usize) -> &str {
        let ai = self.all_index(row);
        self.cells
            .get(ai)
            .and_then(|r| r.get(col))
            .map(|s| s.as_str())
            .unwrap_or("")
    }
}
