use crate::list_items::ListItems;

/// Simple string list item source.
pub struct StringItems {
    items: Vec<String>,
}

impl StringItems {
    pub fn new(items: Vec<String>) -> Self {
        Self { items }
    }

    pub fn items(&self) -> &[String] {
        &self.items
    }

    pub fn items_mut(&mut self) -> &mut Vec<String> {
        &mut self.items
    }
}

impl ListItems for StringItems {
    fn len(&self) -> usize {
        self.items.len()
    }

    fn render_item(&self, index: usize) -> String {
        self.items[index].clone()
    }

    fn set_item(&mut self, index: usize, value: String) -> bool {
        if index < self.items.len() {
            self.items[index] = value;
            true
        } else {
            false
        }
    }
}
