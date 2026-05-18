//! MenuItem — a single entry in a Menu.

/// A single menu item.
pub struct MenuItem {
    label: String,
    id: u16,
    enabled: bool,
}

impl MenuItem {
    pub fn new(label: impl Into<String>, id: u16) -> Self {
        Self {
            label: label.into(),
            id,
            enabled: true,
        }
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    pub fn label(&self) -> &str {
        &self.label
    }
    pub fn id(&self) -> u16 {
        self.id
    }
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
}
