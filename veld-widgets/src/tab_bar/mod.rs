//! TabBar — configurable tab bar with pluggable ordering and overflow.

mod leaf;

use veld_core::event::{HandleResult, KeyCode, KeyEvent};

use crate::tab_order::{FixedOrder, TabOrder};

struct TabEntry {
    label: String,
    dirty: bool,
    closeable: bool,
}

/// Tab bar widget with pluggable ordering, dirty indicators, and overflow.
pub struct TabBar {
    tabs: Vec<TabEntry>,
    order: Vec<usize>,
    active: usize,
    strategy: Box<dyn TabOrder>,
    show_index: bool,
    width: u16,
}

impl Default for TabBar {
    fn default() -> Self {
        Self::new()
    }
}

impl TabBar {
    pub fn new() -> Self {
        Self {
            tabs: Vec::new(),
            order: Vec::new(),
            active: 0,
            strategy: Box::new(FixedOrder),
            show_index: false,
            width: 80,
        }
    }

    pub fn with_order(mut self, strategy: Box<dyn TabOrder>) -> Self {
        self.strategy = strategy;
        self
    }

    pub fn with_show_index(mut self, show: bool) -> Self {
        self.show_index = show;
        self
    }

    pub fn add_tab(&mut self, label: &str, closeable: bool) -> usize {
        let idx = self.tabs.len();
        self.tabs.push(TabEntry {
            label: label.to_string(),
            dirty: false,
            closeable,
        });
        let pos = self.strategy.insert_position(&self.order);
        self.order.insert(pos, idx);
        idx
    }

    pub fn remove_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        self.order.retain(|&i| i != index);
        for v in &mut self.order {
            if *v > index {
                *v -= 1;
            }
        }
        self.clamp_active();
    }

    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    pub fn active(&self) -> usize {
        self.active
    }

    pub fn set_active(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active = index;
            self.strategy.on_activate(&mut self.order, index);
        }
    }

    pub fn set_dirty(&mut self, index: usize, dirty: bool) {
        if let Some(t) = self.tabs.get_mut(index) {
            t.dirty = dirty;
        }
    }

    pub fn is_dirty(&self, index: usize) -> bool {
        self.tabs.get(index).is_some_and(|t| t.dirty)
    }

    pub fn tab_label(&self, index: usize) -> &str {
        self.tabs.get(index).map_or("", |t| &t.label)
    }

    pub fn set_tab_label(&mut self, index: usize, label: &str) {
        if let Some(t) = self.tabs.get_mut(index) {
            t.label = label.to_string();
        }
    }

    pub fn next_tab(&mut self) {
        if self.order.is_empty() {
            return;
        }
        let pos = self.order.iter().position(|&i| i == self.active).unwrap_or(0);
        let next_pos = (pos + 1) % self.order.len();
        self.set_active(self.order[next_pos]);
    }

    pub fn prev_tab(&mut self) {
        if self.order.is_empty() {
            return;
        }
        let pos = self.order.iter().position(|&i| i == self.active).unwrap_or(0);
        let prev_pos = (pos + self.order.len() - 1) % self.order.len();
        self.set_active(self.order[prev_pos]);
    }

    pub fn close_active(&mut self) -> Option<String> {
        if self.tabs.is_empty() || !self.tabs[self.active].closeable {
            return None;
        }
        let label = self.tabs[self.active].label.clone();
        self.remove_tab(self.active);
        Some(label)
    }

    /// Activate tab by M-N index (1-based, in display order).
    pub fn activate_by_index(&mut self, n: usize) {
        if n == 0 || n > self.order.len() {
            return;
        }
        let target = self.order.iter().filter(|&&i| i != self.active).nth(n - 1).copied();
        if let Some(idx) = target {
            self.set_active(idx);
        }
    }

    fn clamp_active(&mut self) {
        if self.tabs.is_empty() {
            self.active = 0;
        } else if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        let m = key.modifiers();
        if key.code() == KeyCode::Right || (key.code() == KeyCode::Tab && m.ctrl() && !m.shift()) {
            self.next_tab();
            HandleResult::Consumed
        } else if key.code() == KeyCode::Left || (key.code() == KeyCode::Tab && m.ctrl() && m.shift()) {
            self.prev_tab();
            HandleResult::Consumed
        } else if key.code() == KeyCode::Char('w') && m.ctrl() {
            self.close_active();
            HandleResult::Consumed
        } else if m.alt() && !m.ctrl() {
            if let KeyCode::Char(c) = key.code() {
                if let Some(n) = c.to_digit(10) {
                    if n >= 1 {
                        self.activate_by_index(n as usize);
                        return HandleResult::Consumed;
                    }
                }
            }
            HandleResult::Ignored
        } else {
            HandleResult::Ignored
        }
    }
}
