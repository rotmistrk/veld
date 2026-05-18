//! SimpleTreeTable — in-memory TreeTableSource backed by TreeNode list.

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

impl TreeTableSource for SimpleTreeTable {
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
        if self.all_nodes[ai].has_children() && !self.all_nodes[ai].expanded() {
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
