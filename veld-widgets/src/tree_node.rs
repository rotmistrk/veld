/// A node in the tree.
pub struct TreeNode {
    label: String,
    depth: u16,
    expanded: bool,
    has_children: bool,
}

impl TreeNode {
    pub fn new(label: &str, depth: u16, has_children: bool) -> Self {
        Self {
            label: label.to_string(),
            depth,
            expanded: false,
            has_children,
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn depth(&self) -> u16 {
        self.depth
    }

    pub fn expanded(&self) -> bool {
        self.expanded
    }

    pub fn has_children(&self) -> bool {
        self.has_children
    }

    pub fn set_expanded(&mut self, expanded: bool) {
        self.expanded = expanded;
    }

    pub fn set_label(&mut self, label: String) {
        self.label = label;
    }
}
