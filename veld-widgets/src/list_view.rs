use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use crate::filterable::Filterable;
use crate::inline_editable::InlineEditable;
use crate::input_line::InputLine;
use crate::list_items::ListItems;
use crate::sat_u16;

/// Scrollable list with single selection and keyboard navigation.
pub struct ListView {
    items: Box<dyn ListItems>,
    selected: usize,
    scroll_offset: usize,
    height: u16,
    editor: Option<InputLine>,
    editing_index: Option<usize>,
    filter_pattern: String,
    visible_indices: Vec<usize>,
}

impl ListView {
    pub fn new(items: Box<dyn ListItems>) -> Self {
        let visible_indices: Vec<usize> = (0..items.len()).collect();
        Self {
            items,
            selected: 0,
            scroll_offset: 0,
            height: 1,
            editor: None,
            editing_index: None,
            filter_pattern: String::new(),
            visible_indices,
        }
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn set_selected(&mut self, index: usize) {
        let len = self.visible_indices.len();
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
        } else if self.height > 0 && self.selected >= self.scroll_offset + self.height as usize {
            self.scroll_offset = self.selected - self.height as usize + 1;
        }
    }

    fn rebuild_visible(&mut self) {
        if self.filter_pattern.is_empty() {
            self.visible_indices = (0..self.items.len()).collect();
        } else {
            let pat = self.filter_pattern.to_lowercase();
            self.visible_indices = (0..self.items.len())
                .filter(|&i| self.items.render_item(i).to_lowercase().contains(&pat))
                .collect();
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        if self.editor.is_some() {
            return self.handle_edit_key(key);
        }
        self.handle_nav_key(key)
    }

    fn handle_edit_key(&mut self, key: &KeyEvent) -> HandleResult {
        match key.code() {
            KeyCode::Enter => {
                self.commit_edit();
                HandleResult::Consumed
            }
            KeyCode::Esc => {
                self.cancel_edit();
                HandleResult::Consumed
            }
            _ => match &mut self.editor {
                Some(ed) => ed.handle_key(key),
                None => HandleResult::Ignored,
            },
        }
    }

    fn handle_nav_key(&mut self, key: &KeyEvent) -> HandleResult {
        let len = self.visible_indices.len();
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
            KeyCode::Enter | KeyCode::F(2) => {
                let item_idx = self.visible_indices[self.selected];
                self.begin_edit(item_idx);
                return HandleResult::Consumed;
            }
            _ => return HandleResult::Ignored,
        }
        self.ensure_visible();
        HandleResult::Consumed
    }
}

impl Filterable for ListView {
    fn set_filter(&mut self, pattern: &str) {
        self.filter_pattern = pattern.to_string();
        self.rebuild_visible();
        self.selected = 0;
        self.scroll_offset = 0;
    }

    fn clear_filter(&mut self) {
        self.filter_pattern.clear();
        self.rebuild_visible();
        self.selected = 0;
        self.scroll_offset = 0;
    }

    fn filter_pattern(&self) -> &str {
        &self.filter_pattern
    }

    fn visible_count(&self) -> usize {
        self.visible_indices.len()
    }

    fn visible_to_item(&self, visible_index: usize) -> usize {
        self.visible_indices[visible_index]
    }

    fn item_to_visible(&self, item_index: usize) -> Option<usize> {
        self.visible_indices.iter().position(|&x| x == item_index)
    }
}

impl InlineEditable for ListView {
    fn begin_edit(&mut self, index: usize) {
        if index >= self.items.len() {
            return;
        }
        let text = self.items.render_item(index);
        self.editor = Some(InputLine::with_text(&text));
        self.editing_index = Some(index);
    }

    fn commit_edit(&mut self) {
        if let (Some(ed), Some(idx)) = (self.editor.take(), self.editing_index.take()) {
            self.items.set_item(idx, ed.text().to_string());
        }
    }

    fn cancel_edit(&mut self) {
        self.editor = None;
        self.editing_index = None;
    }

    fn is_editing(&self) -> bool {
        self.editor.is_some()
    }

    fn edit_value(&self) -> Option<&str> {
        self.editor.as_ref().map(|e| e.text())
    }

    fn editing_index(&self) -> Option<usize> {
        self.editing_index
    }
}

impl LeafContent for ListView {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        self.height = size.h();
        let visible_count = self.height as usize;
        for i in 0..visible_count {
            let vi = self.scroll_offset + i;
            if vi >= self.visible_indices.len() {
                break;
            }
            let item_idx = self.visible_indices[vi];
            let is_editing_row = self.editing_index == Some(item_idx);
            if is_editing_row {
                buf.set_style(StyleId::SELECTION);
                if let Some(ed) = &self.editor {
                    buf.print(Point::new(0, sat_u16(i)), ed.text());
                }
            } else if vi == self.selected {
                buf.set_style(StyleId::SELECTION);
                let text = self.items.render_item(item_idx);
                buf.print(Point::new(0, sat_u16(i)), &text);
            } else {
                buf.set_style(StyleId::DEFAULT);
                let text = self.items.render_item(item_idx);
                buf.print(Point::new(0, sat_u16(i)), &text);
            }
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
            .map(|i| sat_u16(self.items.render_item(i).len()))
            .max()
            .unwrap_or(1)
            .max(1);
        let h = sat_u16(self.visible_indices.len()).clamp(1, 20);
        SizeHint::new(Size::new(1, 1), Size::new(max_w, h), None, Stretch::new(1, 1))
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
