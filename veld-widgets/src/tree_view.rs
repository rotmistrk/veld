//! TreeView — tree widget with expand/collapse, backed by TreeItemSource.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

pub use crate::tree_item_source::TreeItemSource as TreeData;

use crate::expandable::Expandable;
use crate::sat_u16;
use crate::tree_item_source::TreeItemSource;

/// Tree view with expand/collapse behavior.
pub struct TreeView {
    source: Box<dyn TreeItemSource>,
    selected: usize,
    scroll_offset: usize,
    height: u16,
}

impl TreeView {
    pub fn new(source: Box<dyn TreeItemSource>) -> Self {
        Self {
            source,
            selected: 0,
            scroll_offset: 0,
            height: 1,
        }
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn set_selected(&mut self, index: usize) {
        let len = self.source.visible_count();
        self.selected = if len == 0 {
            0
        } else {
            index.min(len - 1)
        };
        self.ensure_visible();
    }

    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    pub fn source(&self) -> &dyn TreeItemSource {
        self.source.as_ref()
    }

    pub fn source_mut(&mut self) -> &mut dyn TreeItemSource {
        self.source.as_mut()
    }

    pub fn set_height(&mut self, h: u16) {
        self.height = h;
    }

    fn ensure_visible(&mut self) {
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.height > 0 && self.selected >= self.scroll_offset + self.height as usize {
            self.scroll_offset = self.selected - self.height as usize + 1;
        }
    }

    fn clamp_selected(&mut self) {
        let len = self.source.visible_count();
        if len == 0 {
            self.selected = 0;
        } else if self.selected >= len {
            self.selected = len - 1;
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        let len = self.source.visible_count();
        if len == 0 {
            return HandleResult::Ignored;
        }
        let h = self.height as usize;
        match key.code() {
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => self.selected = (self.selected + 1).min(len - 1),
            KeyCode::Home => self.selected = 0,
            KeyCode::End => self.selected = len - 1,
            KeyCode::PageUp => self.selected = self.selected.saturating_sub(h),
            KeyCode::PageDown => self.selected = (self.selected + h).min(len - 1),
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.source.toggle(self.selected);
                self.clamp_selected();
            }
            KeyCode::Right => {
                if self.source.is_expandable(self.selected) && !self.source.is_expanded(self.selected) {
                    self.source.expand(self.selected);
                } else if self.selected + 1 < len {
                    self.selected += 1;
                }
            }
            KeyCode::Left => {
                if self.source.is_expandable(self.selected) && self.source.is_expanded(self.selected) {
                    self.source.collapse(self.selected);
                    self.clamp_selected();
                } else if let Some(parent) = self.source.parent_of(self.selected) {
                    self.selected = parent;
                }
            }
            _ => return HandleResult::Ignored,
        }
        self.ensure_visible();
        HandleResult::Consumed
    }
}

impl Expandable for TreeView {
    fn is_expanded(&self, index: usize) -> bool {
        self.source.is_expanded(index)
    }

    fn toggle(&mut self, index: usize) {
        self.source.toggle(index);
        self.clamp_selected();
    }

    fn expand(&mut self, index: usize) {
        self.source.expand(index);
    }

    fn collapse(&mut self, index: usize) {
        self.source.collapse(index);
        self.clamp_selected();
    }

    fn depth(&self, index: usize) -> u16 {
        sat_u16(self.source.depth(index))
    }

    fn has_children(&self, index: usize) -> bool {
        self.source.is_expandable(index)
    }
}

impl LeafContent for TreeView {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        self.height = size.h();
        let visible_rows = self.height as usize;
        for i in 0..visible_rows {
            let vi = self.scroll_offset + i;
            if vi >= self.source.visible_count() {
                break;
            }
            let indent = self.source.depth(vi) * 2;
            let indicator = if self.source.is_expandable(vi) {
                if self.source.is_expanded(vi) {
                    "▼"
                } else {
                    "▶"
                }
            } else {
                " "
            };
            let label = self.source.label(vi);
            let line = format!("{:indent$}{} {}", "", indicator, label, indent = indent);
            if vi == self.selected {
                buf.set_style(StyleId::SELECTION);
            } else {
                buf.set_style(StyleId::DEFAULT);
            }
            buf.print(Point::new(0, sat_u16(i)), &line);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => self.handle_key(key),
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        let h = sat_u16(self.source.visible_count()).clamp(1, 20);
        SizeHint::new(Size::new(1, 1), Size::new(40, h), None, Stretch::new(1, 1))
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
