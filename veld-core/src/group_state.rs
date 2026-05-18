//! GroupState — common state for views that own children (migration compat).

use crate::event::ViewOptions;
use crate::geometry::Rect;
use crate::view::View;
use crate::view_state::ViewState;

/// Common group state — embed in any view that owns children.
pub struct GroupState {
    pub view: ViewState,
    children: Vec<Box<dyn View>>,
    focused: usize,
}

impl GroupState {
    pub fn new(options: ViewOptions) -> Self {
        Self {
            view: ViewState::new(options),
            children: Vec::new(),
            focused: 0,
        }
    }

    pub fn insert(&mut self, child: Box<dyn View>) {
        self.children.push(child);
    }

    pub fn insert_at(&mut self, index: usize, child: Box<dyn View>) {
        self.children.insert(index, child);
    }

    pub fn remove(&mut self, index: usize) -> Box<dyn View> {
        if self.focused >= self.children.len().saturating_sub(1) && self.focused > 0 {
            self.focused -= 1;
        }
        self.children.remove(index)
    }

    pub fn child_count(&self) -> usize {
        self.children.len()
    }
    pub fn focused_index(&self) -> usize {
        self.focused
    }

    pub fn set_focused_index(&mut self, index: usize) {
        if index < self.children.len() {
            self.focused = index;
        }
    }

    pub fn child(&self, index: usize) -> Option<&dyn View> {
        self.children.get(index).map(|c| c.as_ref())
    }

    pub fn child_mut(&mut self, index: usize) -> Option<&mut Box<dyn View>> {
        self.children.get_mut(index)
    }

    pub fn focused_child(&self) -> Option<&dyn View> {
        self.child(self.focused)
    }

    pub fn focused_child_mut(&mut self) -> Option<&mut Box<dyn View>> {
        self.child_mut(self.focused)
    }

    pub fn set_child_bounds(&mut self, index: usize, rect: Rect) {
        if let Some(child) = self.children.get_mut(index) {
            child.resize(rect.size());
        }
    }

    pub fn select_focused(&mut self) {
        if let Some(child) = self.children.get_mut(self.focused) {
            child.select();
        }
    }

    pub fn unselect_focused(&mut self) {
        if let Some(child) = self.children.get_mut(self.focused) {
            child.unselect();
        }
    }

    pub fn switch_focus(&mut self, new_index: usize) {
        if new_index < self.children.len() && new_index != self.focused {
            self.unselect_focused();
            self.focused = new_index;
            self.select_focused();
        }
    }

    pub fn children_iter(&self) -> impl Iterator<Item = &dyn View> {
        self.children.iter().map(|c| c.as_ref())
    }

    pub fn children_iter_mut(&mut self) -> impl Iterator<Item = &mut Box<dyn View>> {
        self.children.iter_mut()
    }

    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }

    pub fn focus_next(&mut self) {
        if !self.children.is_empty() {
            let next = (self.focused + 1) % self.children.len();
            self.switch_focus(next);
        }
    }

    pub fn focus_prev(&mut self) {
        if !self.children.is_empty() {
            let prev = if self.focused == 0 {
                self.children.len() - 1
            } else {
                self.focused - 1
            };
            self.switch_focus(prev);
        }
    }

    pub fn any_dirty(&self) -> bool {
        self.view.is_dirty() || self.children.iter().any(|c| c.dirty())
    }
}
