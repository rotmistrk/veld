//! StatusBar — LeafContent that composes StatusItems.
//!
//! Lays out items left/right, routes events, manages exclusive mode.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::SizeHint;
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use crate::gravity::Gravity;
use crate::status_action::StatusAction;
use crate::status_item::StatusItem;

/// Slot wrapping for active-only items (hidden hotkeys).
enum ItemSlot {
    Full(Box<dyn StatusItem>),
    ActiveOnly(Box<dyn StatusItem>),
}

/// Composable status bar. Implements LeafContent.
pub struct StatusBar {
    items: Vec<ItemSlot>,
    exclusive: Option<usize>,
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            exclusive: None,
        }
    }

    /// Add an item (both active and visible).
    pub fn add(&mut self, item: impl StatusItem + 'static) {
        self.items.push(ItemSlot::Full(Box::new(item)));
    }

    /// Add an item that handles events but has no visible label.
    pub fn add_active_only(&mut self, item: impl StatusItem + 'static) {
        self.items.push(ItemSlot::ActiveOnly(Box::new(item)));
    }

    /// Tick all items (call periodically from event loop).
    pub fn tick(&mut self) {
        for slot in &mut self.items {
            match slot {
                ItemSlot::Full(item) | ItemSlot::ActiveOnly(item) => item.tick(),
            }
        }
    }

    fn item_mut(&mut self, idx: usize) -> Option<&mut dyn StatusItem> {
        match self.items.get_mut(idx)? {
            ItemSlot::Full(item) | ItemSlot::ActiveOnly(item) => Some(item.as_mut()),
        }
    }

    fn handle_action(&mut self, idx: usize, action: StatusAction) -> HandleResult {
        match action {
            StatusAction::Ignored => HandleResult::Ignored,
            StatusAction::Consumed => HandleResult::Consumed,
            StatusAction::Activate => {
                self.exclusive = Some(idx);
                HandleResult::Consumed
            }
            StatusAction::Deactivate => {
                self.exclusive = None;
                HandleResult::Consumed
            }
            StatusAction::Emit(_cmd, _data) => {
                // TODO: emit via ParentHandle once wired
                HandleResult::Consumed
            }
        }
    }

    fn draw_normal(&self, buf: &mut dyn Drawable, w: u16) {
        let mut left_x = 0u16;
        let mut right_labels: Vec<(&str, StyleId)> = Vec::new();

        for slot in &self.items {
            let ItemSlot::Full(item) = slot else {
                continue;
            };
            let label = item.label();
            if label.is_empty() {
                continue;
            }
            let style = item.style_id();
            if item.gravity() == Gravity::Right {
                right_labels.push((label, style));
            } else {
                buf.set_style(style);
                buf.print(Point::new(left_x, 0), label);
                left_x += crate::sat_u16(label.len()) + 1;
            }
        }

        let mut right_x = w;
        for (label, style) in right_labels.iter().rev() {
            let len = crate::sat_u16(label.len());
            if right_x < len + 1 {
                break;
            }
            right_x -= len + 1;
            buf.set_style(*style);
            buf.print(Point::new(right_x, 0), label);
        }
    }
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

impl LeafContent for StatusBar {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        let w = size.w();
        if w == 0 {
            return;
        }
        buf.set_style(StyleId::DEFAULT);
        buf.fill_rect(0, 0, w, 1, ' ');
        if let Some(idx) = self.exclusive {
            if let Some(item) = self.item_mut(idx) {
                item.draw_exclusive(buf, w);
            }
            return;
        }
        self.draw_normal(buf, w);
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        if let Some(idx) = self.exclusive {
            if let Some(item) = self.item_mut(idx) {
                let action = item.handle_event(event);
                if !matches!(action, StatusAction::Ignored) {
                    return self.handle_action(idx, action);
                }
            }
        }
        for i in 0..self.items.len() {
            if let Some(item) = self.item_mut(i) {
                let action = item.handle_event(event);
                if !matches!(action, StatusAction::Ignored) {
                    return self.handle_action(i, action);
                }
            }
        }
        HandleResult::Ignored
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::default()
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::new(false, true, false, false)
    }
}
