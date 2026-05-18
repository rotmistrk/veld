//! Menu — modal popup menu with selectable items.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::SizeHint;
use veld_core::leaf::LeafContent;
use veld_core::style::{GlyphId, StyleId};

use crate::sat_u16;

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

/// Modal popup menu.
pub struct Menu {
    items: Vec<MenuItem>,
    cursor: usize,
}

impl Menu {
    pub fn new(items: Vec<MenuItem>) -> Self {
        Self { items, cursor: 0 }
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn selected_item(&self) -> Option<&MenuItem> {
        self.items.get(self.cursor)
    }
}

impl LeafContent for Menu {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        let w = size.w();
        let h = size.h();
        if w < 4 || h < 3 {
            return;
        }

        // Border
        buf.set_style(StyleId::BORDER);
        buf.hline(0, 1, w as i16 - 2, GlyphId::BORDER_DIALOG);
        buf.hline(h as i16 - 1, 1, w as i16 - 2, GlyphId::BORDER_DIALOG);
        buf.vline(0, 1, h as i16 - 2, GlyphId::BORDER_DIALOG);
        buf.vline(w as i16 - 1, 1, h as i16 - 2, GlyphId::BORDER_DIALOG);
        buf.put_glyph(Point::new(0, 0), GlyphId::BORDER_DIALOG);
        buf.put_glyph(Point::new(w - 1, 0), GlyphId::BORDER_DIALOG);
        buf.put_glyph(Point::new(0, h - 1), GlyphId::BORDER_DIALOG);
        buf.put_glyph(Point::new(w - 1, h - 1), GlyphId::BORDER_DIALOG);

        // Items
        let inner_w = (w as usize).saturating_sub(4);
        for (i, item) in self.items.iter().enumerate() {
            let row = sat_u16(i) + 1;
            if row >= h - 1 {
                break;
            }
            let style = if !item.enabled {
                StyleId::INVISIBLE
            } else if i == self.cursor {
                StyleId::SELECTION
            } else {
                StyleId::DEFAULT
            };
            buf.set_style(style);
            buf.fill_rect(1, row as i16, w - 2, 1, ' ');
            let vis: String = item.label.chars().take(inner_w).collect();
            buf.print(Point::new(2, row), &vis);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        let Event::Key(key) = event else {
            return HandleResult::Consumed;
        };
        match key.code() {
            KeyCode::Up => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                }
                HandleResult::Consumed
            }
            KeyCode::Down => {
                if self.cursor + 1 < self.items.len() {
                    self.cursor += 1;
                }
                HandleResult::Consumed
            }
            KeyCode::Enter | KeyCode::Esc => HandleResult::Consumed,
            _ => HandleResult::Consumed,
        }
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::default()
    }
    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
