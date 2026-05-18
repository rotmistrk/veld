//! TreeTableView — tree + columns with expand/collapse and sort.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use crate::columnar::Columnar;
use crate::expandable::Expandable;
use crate::sat_u16;
use crate::sort_dir::SortDir;
use crate::tree_table_source::TreeTableSource;

/// Column separator character.
const COL_SEP: char = '\u{2502}';

struct ColumnDef {
    title: String,
    width: u16,
}

/// Tree table view: tree expand/collapse in first column + data columns.
pub struct TreeTableView {
    source: Box<dyn TreeTableSource>,
    columns: Vec<ColumnDef>,
    selected: usize,
    scroll_offset: usize,
    height: u16,
    sort: Option<(usize, SortDir)>,
}

impl TreeTableView {
    pub fn new(source: Box<dyn TreeTableSource>, titles: &[&str], widths: &[u16]) -> Self {
        let columns = titles
            .iter()
            .zip(widths.iter())
            .map(|(t, &w)| ColumnDef {
                title: (*t).to_string(),
                width: w,
            })
            .collect();
        Self {
            source,
            columns,
            selected: 0,
            scroll_offset: 0,
            height: 1,
            sort: None,
        }
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn set_selected(&mut self, index: usize) {
        let len = self.source.visible_count();
        self.selected = index.min(len.saturating_sub(1));
        self.ensure_visible();
    }

    pub fn set_height(&mut self, h: u16) {
        self.height = h;
    }

    pub fn source(&self) -> &dyn TreeTableSource {
        self.source.as_ref()
    }

    fn ensure_visible(&mut self) {
        let data_h = self.height.saturating_sub(1) as usize;
        if data_h == 0 {
            return;
        }
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset + data_h {
            self.scroll_offset = self.selected - data_h + 1;
        }
    }

    fn clamp_selected(&mut self) {
        let len = self.source.visible_count();
        self.selected = self.selected.min(len.saturating_sub(1));
    }

    fn pad_or_trunc(s: &str, w: usize) -> String {
        let n = s.chars().count();
        if n >= w {
            s.chars().take(w).collect()
        } else {
            let mut out = s.to_string();
            out.extend(std::iter::repeat_n(' ', w - n));
            out
        }
    }

    fn format_header(&self) -> String {
        let mut out = String::new();
        for (i, col) in self.columns.iter().enumerate() {
            if i > 0 {
                out.push(COL_SEP);
            }
            out.push_str(&Self::pad_or_trunc(&col.title, col.width as usize));
        }
        out
    }

    fn format_row(&self, row: usize) -> String {
        let mut out = String::new();
        for (i, col) in self.columns.iter().enumerate() {
            if i > 0 {
                out.push(COL_SEP);
            }
            let cell = if i == 0 {
                let indent = self.source.depth(row) * 2;
                let ind = if self.source.is_expandable(row) {
                    if self.source.is_expanded(row) {
                        "▼"
                    } else {
                        "▶"
                    }
                } else {
                    " "
                };
                format!("{:indent$}{} {}", "", ind, self.source.label(row), indent = indent)
            } else {
                self.source.cell(row, i - 1).to_string()
            };
            out.push_str(&Self::pad_or_trunc(&cell, col.width as usize));
        }
        out
    }

    fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        let len = self.source.visible_count();
        if len == 0 {
            return HandleResult::Ignored;
        }
        let data_h = self.height.saturating_sub(1) as usize;
        match key.code() {
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => self.selected = (self.selected + 1).min(len - 1),
            KeyCode::Home => self.selected = 0,
            KeyCode::End => self.selected = len - 1,
            KeyCode::PageUp => self.selected = self.selected.saturating_sub(data_h),
            KeyCode::PageDown => self.selected = (self.selected + data_h).min(len - 1),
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

impl Expandable for TreeTableView {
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

impl Columnar for TreeTableView {
    fn column_count(&self) -> usize {
        self.columns.len()
    }
    fn column_title(&self, col: usize) -> &str {
        self.columns.get(col).map(|c| c.title.as_str()).unwrap_or("")
    }
    fn column_width(&self, col: usize) -> u16 {
        self.columns.get(col).map(|c| c.width).unwrap_or(0)
    }
    fn set_column_width(&mut self, col: usize, width: u16) {
        if let Some(c) = self.columns.get_mut(col) {
            c.width = width;
        }
    }
    fn sort_column(&self) -> Option<(usize, SortDir)> {
        self.sort
    }
    fn set_sort(&mut self, col: usize, dir: SortDir) {
        self.sort = Some((col, dir));
    }
}

impl LeafContent for TreeTableView {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        self.height = size.h();
        buf.set_style(StyleId::BORDER);
        buf.print(Point::new(0, 0), &self.format_header());
        let data_h = self.height.saturating_sub(1) as usize;
        for i in 0..data_h {
            let row_idx = self.scroll_offset + i;
            if row_idx >= self.source.visible_count() {
                break;
            }
            buf.set_style(if row_idx == self.selected {
                StyleId::SELECTION
            } else {
                StyleId::DEFAULT
            });
            buf.print(Point::new(0, sat_u16(i + 1)), &self.format_row(row_idx));
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => self.handle_key(key),
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        let total_w: u16 =
            self.columns.iter().map(|c| c.width).sum::<u16>() + sat_u16(self.columns.len().saturating_sub(1));
        let h = (sat_u16(self.source.visible_count()) + 1).clamp(2, 20);
        SizeHint::new(Size::new(1, 1), Size::new(total_w.max(1), h), None, Stretch::new(1, 1))
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
