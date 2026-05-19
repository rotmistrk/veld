//! StatusPicker — unified prefix/filter/dmenu widget for the status bar.
//!
//! Combines key-prefix menus, dmenu-style filtering, and nested hierarchies
//! into one exclusive StatusItemContent.

mod picker_logic;

use veld_core::event::KeyEvent;

use crate::gravity::Gravity;
use crate::nav_keys::NavKeys;
use crate::picker_entry::PickerEntry;
use crate::status_item_content::PendingEmit;

/// Saved state when descending into a nested level.
struct PickerLevel {
    entries: Vec<PickerEntry>,
    descended_from: usize,
    cursor: usize,
    filter: String,
}

/// Unified picker for status bar: prefix keys, filter, dmenu.
pub struct StatusPicker {
    pub(crate) activate_keys: Vec<KeyEvent>,
    pub(crate) label_text: String,
    pub(crate) gravity: Gravity,
    pub(crate) entries: Vec<PickerEntry>,
    pub(crate) nav: NavKeys,
    // Runtime state
    active: bool,
    filter: String,
    cursor: usize,
    scroll_offset: usize,
    stack: Vec<PickerLevel>,
    pending: Option<PendingEmit>,
}

impl StatusPicker {
    pub fn new(activate_keys: &[KeyEvent], label: impl Into<String>) -> Self {
        Self {
            activate_keys: activate_keys.to_vec(),
            label_text: label.into(),
            gravity: Gravity::Left,
            entries: Vec::new(),
            nav: NavKeys::new(),
            active: false,
            filter: String::new(),
            cursor: 0,
            scroll_offset: 0,
            stack: Vec::new(),
            pending: None,
        }
    }

    pub fn gravity(mut self, g: Gravity) -> Self {
        self.gravity = g;
        self
    }
    pub fn nav_keys(mut self, nav: NavKeys) -> Self {
        self.nav = nav;
        self
    }

    pub fn bind(mut self, key: char, command: u16, label: impl Into<String>) -> Self {
        self.entries.push(PickerEntry::new(label, command).with_key(key));
        self
    }

    pub fn entry(mut self, label: impl Into<String>, command: u16) -> Self {
        self.entries.push(PickerEntry::new(label, command));
        self
    }

    pub fn nest(mut self, key: char, label: impl Into<String>, children: Vec<PickerEntry>) -> Self {
        self.entries
            .push(PickerEntry::new(label, 0).with_key(key).with_children(children));
        self
    }

    /// Replace entries dynamically (for LSP/MCP integration).
    pub fn set_entries(&mut self, entries: Vec<PickerEntry>) {
        self.entries = entries;
        self.cursor = 0;
        self.filter.clear();
    }

    pub(crate) fn filtered_indices(&self) -> Vec<usize> {
        if self.filter.is_empty() {
            return (0..self.entries.len()).collect();
        }
        let f = self.filter.to_lowercase();
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.label().to_lowercase().contains(&f))
            .map(|(i, _)| i)
            .collect()
    }

    pub(crate) fn activate(&mut self) {
        self.active = true;
        self.filter.clear();
        self.cursor = 0;
        self.scroll_offset = 0;
    }

    pub(crate) fn deactivate(&mut self) {
        self.active = false;
        self.filter.clear();
        self.cursor = 0;
        self.stack.clear();
    }

    pub(crate) fn descend(&mut self, idx: usize) {
        if !self.entries[idx].has_children() {
            return;
        }
        let children = self.entries[idx].take_children();
        let old_entries = std::mem::replace(&mut self.entries, children);
        self.stack.push(PickerLevel {
            entries: old_entries,
            descended_from: idx,
            cursor: self.cursor,
            filter: std::mem::take(&mut self.filter),
        });
        self.cursor = 0;
        self.filter.clear();
    }

    pub(crate) fn ascend(&mut self) -> bool {
        if let Some(level) = self.stack.pop() {
            let current = std::mem::replace(&mut self.entries, level.entries);
            // Restore children to the entry we descended from
            self.entries[level.descended_from].restore_children(current);
            self.cursor = level.cursor;
            self.filter = level.filter;
            true
        } else {
            false
        }
    }
}
