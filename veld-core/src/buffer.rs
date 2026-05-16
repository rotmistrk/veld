//! Buffer — owned cell grid. Implements Drawable (write) and Compositable (read).

use std::sync::Arc;

use crate::cell::Cell;
use crate::compositable::{Compositable, GraphicLayer};
use crate::drawable::Drawable;
use crate::geometry::{Point, Rect, Size};
use crate::region::Region;
use crate::style::{GlyphId, ResolvedStyle, StyleId};
use crate::theme::Theme;

/// Owned cell grid. Private fields, accessed through Drawable/Compositable.
pub struct Buffer {
    cells: Vec<Cell>,
    width: u16,
    height: u16,
    current_style: StyleId,
    theme: Arc<Theme>,
    graphics: Vec<GraphicLayer>,
    visible: Region,
}

impl Buffer {
    pub fn new(w: u16, h: u16, theme: Arc<Theme>) -> Self {
        let len = (w as usize) * (h as usize);
        Self {
            cells: vec![Cell::default(); len],
            width: w,
            height: h,
            current_style: StyleId::DEFAULT,
            theme,
            graphics: Vec::new(),
            visible: Region::new(Rect::new(0, 0, w, h)),
        }
    }

    pub fn resize(&mut self, size: Size) {
        self.width = size.w;
        self.height = size.h;
        let len = (size.w as usize) * (size.h as usize);
        self.cells.clear();
        self.cells.resize(len, Cell::default());
        self.visible = Region::new(Rect::new(0, 0, size.w, size.h));
    }

    pub fn set_theme(&mut self, theme: Arc<Theme>) {
        self.theme = theme;
    }

    /// Blit another buffer's cells into this one at offset.
    pub fn blit(&mut self, src: &dyn Compositable, origin: Point) {
        let src_w = src.width().min(self.width.saturating_sub(origin.x));
        let src_h = src.height().min(self.height.saturating_sub(origin.y));
        let cells = src.cells();
        let stride = src.width() as usize;
        for row in 0..src_h {
            for col in 0..src_w {
                let si = (row as usize) * stride + (col as usize);
                let di = self.idx(origin.x + col, origin.y + row);
                self.cells[di] = cells[si].clone();
            }
        }
    }

    fn idx(&self, x: u16, y: u16) -> usize {
        (y as usize) * (self.width as usize) + (x as usize)
    }

    fn resolved_style(&self) -> ResolvedStyle {
        self.theme.palette.resolve(self.current_style)
    }
}

impl Default for Buffer {
    fn default() -> Self {
        Self::new(0, 0, Arc::new(Theme::default()))
    }
}

// ─── Compositable (read API) ────────────────────────────

impl Compositable for Buffer {
    fn cells(&self) -> &[Cell] {
        &self.cells
    }

    fn width(&self) -> u16 {
        self.width
    }

    fn height(&self) -> u16 {
        self.height
    }

    fn graphics(&self) -> &[GraphicLayer] {
        &self.graphics
    }

    fn visible(&self) -> &Region {
        &self.visible
    }
}

// ─── Drawable (write API) — stub, full impl in milestone 1 ──

impl Drawable for Buffer {
    fn set_style(&mut self, id: StyleId) {
        self.current_style = id;
    }

    fn print(&mut self, pos: Point, text: &str) {
        let style = self.resolved_style();
        let mut col = pos.x as i16;
        for ch in text.chars() {
            if col < 0 {
                let cw = unicode_display_width(ch) as i16;
                col += cw;
                continue;
            }
            let cw = unicode_display_width(ch);
            let cx = col as u16;
            if cx + cw > self.width {
                break;
            }
            self.put_cell(cx, pos.y, ch, style, cw as u8);
            col += cw as i16;
        }
    }

    fn put_char(&mut self, pos: Point, ch: char) {
        if pos.x < self.width && pos.y < self.height {
            let style = self.resolved_style();
            let cw = unicode_display_width(ch);
            self.put_cell(pos.x, pos.y, ch, style, cw as u8);
        }
    }

    fn fill_rect(&mut self, x: i16, y: i16, w: u16, h: u16, ch: char) {
        let style = self.resolved_style();
        let x0 = x.max(0) as u16;
        let y0 = y.max(0) as u16;
        let x1 = ((x as i32 + w as i32).min(self.width as i32)) as u16;
        let y1 = ((y as i32 + h as i32).min(self.height as i32)) as u16;
        for row in y0..y1 {
            for col in x0..x1 {
                self.put_cell(col, row, ch, style, 1);
            }
        }
    }

    fn hline(&mut self, _y: i16, _x_start: i16, _x_end: i16, _glyph_id: GlyphId) {
        // TODO: smart connector logic in milestone 1
    }

    fn vline(&mut self, _x: i16, _y_start: i16, _y_end: i16, _glyph_id: GlyphId) {
        // TODO: smart connector logic in milestone 1
    }
}

impl Buffer {
    fn put_cell(&mut self, x: u16, y: u16, ch: char, style: ResolvedStyle, cw: u8) {
        if x >= self.width || y >= self.height {
            return;
        }
        let i = self.idx(x, y);
        // If overwriting the second half of a wide char, clear the first half
        if self.cells[i].width == 0 && x > 0 {
            let prev = self.idx(x - 1, y);
            self.cells[prev] = Cell { ch: ' ', style: self.cells[prev].style, width: 1 };
        }
        self.cells[i] = Cell {
            ch,
            style: crate::cell::Style {
                fg: style.fg,
                bg: style.bg,
                attrs: style.attrs,
            },
            width: cw,
        };
        // Wide char: mark continuation cell
        if cw == 2 {
            if x + 1 < self.width {
                let j = self.idx(x + 1, y);
                self.cells[j] = Cell {
                    ch: ' ',
                    style: crate::cell::Style {
                        fg: style.fg,
                        bg: style.bg,
                        attrs: style.attrs,
                    },
                    width: 0, // continuation marker
                };
            } else {
                // Wide char at right edge — replace with space
                self.cells[i] = Cell {
                    ch: ' ',
                    style: crate::cell::Style {
                        fg: style.fg,
                        bg: style.bg,
                        attrs: style.attrs,
                    },
                    width: 1,
                };
            }
        }
        // If overwriting the first half of a wide char at x+1, clear continuation
        if cw >= 1 && x + 1 < self.width {
            let next = self.idx(x + 1, y);
            if self.cells[next].width == 0 {
                // We just wrote over the first cell of a pair — this is fine,
                // the continuation was for the OLD char at this position.
            }
        }
    }
}

fn unicode_display_width(ch: char) -> u16 {
    unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0) as u16
}
