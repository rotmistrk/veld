use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;

/// Column separator character. Resolved from GlyphId::DIVIDER_VERT at theme level.
/// TODO: resolve dynamically when Drawable exposes glyph resolution to formatters.
const COL_SEP: char = '\u{2502}';
use veld_core::style::StyleId;

use crate::columnar::Columnar;
use crate::sat_u16;
use crate::sort_dir::SortDir;
use crate::table_items::TableItems;

struct ColumnDef {
    title: String,
    width: u16,
}

/// Table view with column headers, resizable widths, and sort indicators.
pub struct TableView {
    items: Box<dyn TableItems>,
    columns: Vec<ColumnDef>,
    selected: usize,
    scroll_offset: usize,
    height: u16,
    sort: Option<(usize, SortDir)>,
}

impl TableView {
    pub fn new(items: Box<dyn TableItems>, titles: &[&str], widths: &[u16]) -> Self {
        let columns = titles
            .iter()
            .zip(widths.iter())
            .map(|(t, &w)| ColumnDef {
                title: (*t).to_string(),
                width: w,
            })
            .collect();
        Self {
            items,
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
        let len = self.items.row_count();
        self.selected = if len == 0 {
            0
        } else {
            index.min(len - 1)
        };
        self.ensure_visible();
    }

    pub fn set_height(&mut self, h: u16) {
        self.height = h;
    }

    pub fn items(&self) -> &dyn TableItems {
        self.items.as_ref()
    }

    pub fn items_mut(&mut self) -> &mut dyn TableItems {
        self.items.as_mut()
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

    fn format_header(&self) -> String {
        let mut out = String::new();
        for (i, col) in self.columns.iter().enumerate() {
            if i > 0 {
                out.push(COL_SEP);
            }
            let indicator = match self.sort {
                Some((si, SortDir::Asc)) if si == i => "▲",
                Some((si, SortDir::Desc)) if si == i => "▼",
                _ => "",
            };
            let title_with_ind = format!("{}{}", col.title, indicator);
            let w = col.width as usize;
            let char_len = title_with_ind.chars().count();
            if char_len >= w {
                let truncated: String = title_with_ind.chars().take(w).collect();
                out.push_str(&truncated);
            } else {
                out.push_str(&title_with_ind);
                for _ in 0..(w - char_len) {
                    out.push(' ');
                }
            }
        }
        out
    }

    fn format_data_row(&self, row: usize) -> String {
        let mut out = String::new();
        for (i, col) in self.columns.iter().enumerate() {
            if i > 0 {
                out.push(COL_SEP);
            }
            let cell = self.items.cell(row, i);
            let w = col.width as usize;
            let char_len = cell.chars().count();
            if char_len >= w {
                let truncated: String = cell.chars().take(w).collect();
                out.push_str(&truncated);
            } else {
                out.push_str(cell);
                for _ in 0..(w - char_len) {
                    out.push(' ');
                }
            }
        }
        out
    }

    fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        let len = self.items.row_count();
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
            _ => return HandleResult::Ignored,
        }
        self.ensure_visible();
        HandleResult::Consumed
    }
}

impl Columnar for TableView {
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

impl LeafContent for TableView {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        self.height = size.h();
        // Draw header
        buf.set_style(StyleId::BORDER);
        let header = self.format_header();
        buf.print(Point::new(0, 0), &header);
        // Draw data rows
        let data_h = self.height.saturating_sub(1) as usize;
        for i in 0..data_h {
            let row_idx = self.scroll_offset + i;
            if row_idx >= self.items.row_count() {
                break;
            }
            if row_idx == self.selected {
                buf.set_style(StyleId::SELECTION);
            } else {
                buf.set_style(StyleId::DEFAULT);
            }
            let row_text = self.format_data_row(row_idx);
            buf.print(Point::new(0, sat_u16(i + 1)), &row_text);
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
        let h = (sat_u16(self.items.row_count()) + 1).clamp(2, 20);
        SizeHint::new(Size::new(1, 1), Size::new(total_w.max(1), h), None, Stretch::new(1, 1))
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
