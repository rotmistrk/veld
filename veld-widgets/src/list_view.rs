use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use crate::list_items::ListItems;

/// Scrollable list with single selection and keyboard navigation.
pub struct ListView {
    items: Box<dyn ListItems>,
    selected: usize,
    scroll_offset: usize,
    height: u16,
}

impl ListView {
    pub fn new(items: Box<dyn ListItems>) -> Self {
        Self {
            items,
            selected: 0,
            scroll_offset: 0,
            height: 1,
        }
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn set_selected(&mut self, index: usize) {
        let len = self.items.len();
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

    pub fn items(&self) -> &dyn ListItems {
        self.items.as_ref()
    }

    pub fn items_mut(&mut self) -> &mut dyn ListItems {
        self.items.as_mut()
    }

    pub fn set_height(&mut self, h: u16) {
        self.height = h;
    }

    pub fn ensure_visible(&mut self) {
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        }
        let h = self.height as usize;
        if h > 0 && self.selected >= self.scroll_offset + h {
            self.scroll_offset = self.selected - h + 1;
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        let len = self.items.len();
        if len == 0 {
            return HandleResult::Ignored;
        }
        let h = self.height as usize;
        match key.code() {
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
            }
            KeyCode::Down => {
                self.selected = (self.selected + 1).min(len - 1);
            }
            KeyCode::Home => {
                self.selected = 0;
            }
            KeyCode::End => {
                self.selected = len - 1;
            }
            KeyCode::PageUp => {
                self.selected = self.selected.saturating_sub(h);
            }
            KeyCode::PageDown => {
                self.selected = (self.selected + h).min(len - 1);
            }
            _ => return HandleResult::Ignored,
        }
        self.ensure_visible();
        HandleResult::Consumed
    }
}

impl LeafContent for ListView {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        self.height = size.h();
        let visible_count = self.height as usize;
        for i in 0..visible_count {
            let item_idx = self.scroll_offset + i;
            if item_idx >= self.items.len() {
                break;
            }
            if item_idx == self.selected {
                buf.set_style(StyleId::SELECTION);
            } else {
                buf.set_style(StyleId::DEFAULT);
            }
            let text = self.items.render_item(item_idx);
            buf.print(Point::new(0, i as u16), &text);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => self.handle_key(key),
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        let max_w = (0..self.items.len())
            .map(|i| self.items.render_item(i).len() as u16)
            .max()
            .unwrap_or(1)
            .max(1);
        let h = (self.items.len() as u16).clamp(1, 20);
        SizeHint::new(Size::new(1, 1), Size::new(max_w, h), None, Stretch::new(1, 1))
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
