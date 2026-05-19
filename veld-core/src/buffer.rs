//! Buffer — owned cell grid. Implements Drawable (write) and Compositable (read).

use std::sync::Arc;

use crate::cell::Cell;
use crate::compositable::{Compositable, Fit, Graphic, GraphicLayer, GraphicLayerData};
use crate::drawable::{Drawable, ViewBuffer};
use crate::geometry::{Point, Rect, Size};
use crate::region::Region;
use crate::style::{Glyph, GlyphId, LineChars, StyleId};
use crate::theme::Theme;

/// Owned cell grid. Private fields, accessed through Drawable/Compositable.
pub struct Buffer {
    cells: Vec<Cell>,
    width: u16,
    height: u16,
    current_style: StyleId,
    theme: Arc<dyn Theme>,
    graphics: Vec<Box<dyn GraphicLayer>>,
    visible: Region,
}

impl Buffer {
    pub fn new(w: u16, h: u16, theme: Arc<dyn Theme>) -> Self {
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

    pub fn set_theme(&mut self, theme: Arc<dyn Theme>) {
        self.theme = theme;
    }

    pub fn theme(&self) -> &dyn Theme {
        &*self.theme
    }

    fn idx(&self, x: u16, y: u16) -> usize {
        (y as usize) * (self.width as usize) + (x as usize)
    }

    fn put_cell(&mut self, x: u16, y: u16, ch: char, style: StyleId, cw: u8) {
        if x >= self.width || y >= self.height {
            return;
        }
        let i = self.idx(x, y);
        // Overwriting second half of a wide char → clear first half
        if self.cells[i].width() == 0 && x > 0 {
            let prev = self.idx(x - 1, y);
            self.cells[prev] = Cell::new(' ', self.cells[prev].style(), 1);
        }
        // Overwriting first half of a wide char → clear second half
        if self.cells[i].width() == 2 && x + 1 < self.width {
            let next = self.idx(x + 1, y);
            self.cells[next] = Cell::new(' ', self.cells[next].style(), 1);
        }
        self.cells[i] = Cell::new(ch, style, cw);
        // Wide char: mark continuation cell
        if cw == 2 {
            if x + 1 < self.width {
                let j = self.idx(x + 1, y);
                self.cells[j] = Cell::new(' ', style, 0);
            } else {
                // Wide char at right edge → replace with space
                self.cells[i] = Cell::new(' ', style, 1);
            }
        }
    }
}

impl Default for Buffer {
    fn default() -> Self {
        Self::new(0, 0, Arc::new(crate::theme::BasicTheme::default()))
    }
}

// ─── Compositable (read API) ──────────────────────────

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

    fn graphics(&self) -> &[Box<dyn GraphicLayer>] {
        &self.graphics
    }

    fn visible(&self) -> &Region {
        &self.visible
    }
}

// ─── Line connector helpers ─────────────────────────

use crate::line_connect::{bits_to_char, char_to_bits, DOWN, LEFT, RIGHT, UP};

// ─── Drawable (write API) ───────────────────────────

impl Buffer {
    fn draw_line_cell(&mut self, x: u16, y: u16, new_bits: u8, lc: &LineChars) {
        let existing = self.cells[self.idx(x, y)].ch();
        let old_bits = char_to_bits(existing, lc);
        let combined = old_bits | new_bits;
        let ch = bits_to_char(combined, lc);
        self.put_cell(x, y, ch, self.current_style, 1);
    }
}

impl Drawable for Buffer {
    fn set_style(&mut self, id: StyleId) {
        self.current_style = id;
    }

    fn print(&mut self, pos: Point, text: &str) {
        let style = self.current_style;
        let mut col = pos.x() as i16;
        for ch in text.chars() {
            if col < 0 {
                col += unicode_display_width(ch) as i16;
                continue;
            }
            let cw = unicode_display_width(ch);
            // col is >= 0 here (checked above), cast is safe
            let cx = col.unsigned_abs();
            if cx + cw > self.width {
                break;
            }
            // cw is at most 2, fits in u8
            let cw8 = u8::try_from(cw).unwrap_or(2);
            self.put_cell(cx, pos.y(), ch, style, cw8);
            col += cw as i16;
        }
    }

    fn put_char(&mut self, pos: Point, ch: char) {
        if pos.x() < self.width && pos.y() < self.height {
            let style = self.current_style;
            let cw = unicode_display_width(ch);
            // cw is at most 2, fits in u8
            let cw8 = u8::try_from(cw).unwrap_or(2);
            self.put_cell(pos.x(), pos.y(), ch, style, cw8);
        }
    }

    fn put_glyph(&mut self, pos: Point, glyph_id: GlyphId) {
        let ch = match self.theme.resolve_glyph(glyph_id) {
            Glyph::Char(c) => c,
            Glyph::Pair(l, _) => l,
            Glyph::Line(lc) => lc.h(),
            Glyph::Segment(_, _, full) => full,
            Glyph::Seq(frames) => frames.first().copied().unwrap_or(' '),
        };
        self.put_char(pos, ch);
    }

    fn fill_rect(&mut self, x: i16, y: i16, w: u16, h: u16, ch: char) {
        let style = self.current_style;
        let x0 = x.max(0).unsigned_abs();
        let y0 = y.max(0).unsigned_abs();
        let x1 = u16::try_from((i32::from(x) + i32::from(w)).min(i32::from(self.width))).unwrap_or(0);
        let y1 = u16::try_from((i32::from(y) + i32::from(h)).min(i32::from(self.height))).unwrap_or(0);
        for row in y0..y1 {
            for col in x0..x1 {
                self.put_cell(col, row, ch, style, 1);
            }
        }
    }

    fn hline(&mut self, y: i16, x_start: i16, x_end: i16, glyph_id: GlyphId) {
        let lc = match self.theme.resolve_glyph(glyph_id) {
            Glyph::Line(lc) => lc,
            _ => return,
        };
        if y < 0 || y >= self.height as i16 {
            return;
        }
        let (a, b) = if x_start <= x_end {
            (x_start, x_end)
        } else {
            (x_end, x_start)
        };
        let x0 = a.max(0).unsigned_abs();
        let x1 = (b.min(self.width as i16 - 1)).unsigned_abs();
        let row = y.unsigned_abs();
        for col in x0..=x1 {
            self.draw_line_cell(col, row, LEFT | RIGHT, &lc);
        }
    }

    fn vline(&mut self, x: i16, y_start: i16, y_end: i16, glyph_id: GlyphId) {
        let lc = match self.theme.resolve_glyph(glyph_id) {
            Glyph::Line(lc) => lc,
            _ => return,
        };
        if x < 0 || x >= self.width as i16 {
            return;
        }
        let (a, b) = if y_start <= y_end {
            (y_start, y_end)
        } else {
            (y_end, y_start)
        };
        let y0 = a.max(0).unsigned_abs();
        let y1 = (b.min(self.height as i16 - 1)).unsigned_abs();
        let col = x.unsigned_abs();
        for row in y0..=y1 {
            self.draw_line_cell(col, row, UP | DOWN, &lc);
        }
    }

    fn add_graphic(&mut self, x: u16, y: u16, w: u16, h: u16, fit: Fit, graphic: Graphic) {
        let rect = crate::geometry::Rect::new(x, y, w, h);
        self.graphics
            .push(Box::new(GraphicLayerData::new(rect, rect, graphic, 0, 255, fit)));
    }
}

fn unicode_display_width(ch: char) -> u16 {
    // Character width is at most 2, so truncation is impossible.
    u16::try_from(unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0)).unwrap_or(2)
}

// ─── ViewBuffer (lifecycle API) ─────────────────────────

impl ViewBuffer for Buffer {
    fn resize(&mut self, size: Size) {
        self.width = size.w();
        self.height = size.h();
        let len = (size.w() as usize) * (size.h() as usize);
        self.cells.clear();
        self.cells.resize(len, Cell::default());
        self.visible = Region::new(Rect::new(0, 0, size.w(), size.h()));
    }

    fn blit(&mut self, src: &dyn Compositable, origin: Point) {
        let src_w = src.width().min(self.width.saturating_sub(origin.x()));
        let src_h = src.height().min(self.height.saturating_sub(origin.y()));
        let cells = src.cells();
        let stride = src.width() as usize;
        for row in 0..src_h {
            for col in 0..src_w {
                let si = (row as usize) * stride + (col as usize);
                if cells[si].is_transparent() {
                    continue;
                }
                // Case 1: wide char primary at last visible column → write space
                let cell = if cells[si].width() == 2 && col + 1 >= src_w {
                    Cell::new(' ', cells[si].style(), 1)
                } else {
                    cells[si].clone()
                };
                let dx = origin.x() + col;
                let dy = origin.y() + row;
                let di = self.idx(dx, dy);
                // Case 2: overwriting continuation cell → clear its primary
                if self.cells[di].width() == 0 && dx > 0 {
                    let pi = self.idx(dx - 1, dy);
                    self.cells[pi] = Cell::new(' ', self.cells[pi].style(), 1);
                }
                // Case 3: overwriting primary of wide char → clear continuation
                if self.cells[di].width() == 2 && dx + 1 < self.width {
                    let ci = self.idx(dx + 1, dy);
                    self.cells[ci] = Cell::new(' ', self.cells[ci].style(), 1);
                }
                self.cells[di] = cell;
            }
        }
    }
}
