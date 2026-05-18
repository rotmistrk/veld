//! Draw implementation for EditorView.

use veld_core::drawable::Drawable;
use veld_core::geometry::{Point, Size};
use veld_core::style::StyleId;
use veld_edit::highlight::HighlightSpan;

use super::EditorView;
use crate::sat_u16;

impl EditorView {
    pub(super) fn draw_impl(&mut self, buf: &mut dyn Drawable, size: Size, focused: bool) {
        let (w, h) = (size.w(), size.h());
        if w == 0 || h == 0 {
            return;
        }
        self.gutter_width = self.compute_gutter_width();
        self.viewport.set_size(w, h);
        let sb_w = u16::from(self.config.show_scrollbar_v());
        let text_width = w.saturating_sub(self.gutter_width).saturating_sub(sb_w);
        if text_width == 0 {
            return;
        }
        self.sync_wrap_layout();
        let cursor = self.editor.cursor();
        self.viewport
            .ensure_cursor_visible(cursor.line(), cursor.col(), self.wrap_layout.as_ref());
        let draw_height = if self.command_line_active {
            h.saturating_sub(1)
        } else {
            h
        };
        let (first_line, last_line) = self.viewport.visible_line_range(self.wrap_layout.as_ref());
        let highlights = self.get_highlights(first_line, last_line);
        let total_lines = self.editor.buffer().line_count();
        self.draw_visible_lines(
            buf,
            first_line,
            last_line,
            draw_height,
            text_width,
            &highlights,
            focused,
        );
        if self.config.show_scrollbar_v() && draw_height > 0 {
            self.draw_scrollbar(buf, w - 1, draw_height, first_line, total_lines);
        }
        if self.command_line_active && h > 0 {
            self.draw_command_line(buf, h - 1, w);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_visible_lines(
        &self,
        buf: &mut dyn Drawable,
        first_line: usize,
        last_line: usize,
        draw_height: u16,
        text_width: u16,
        highlights: &[Vec<HighlightSpan>],
        focused: bool,
    ) {
        let cursor = self.editor.cursor();
        let mut phys_row: u16 = 0;
        for line_idx in first_line..=last_line {
            if phys_row >= draw_height {
                break;
            }
            let line_text = self.editor.line(line_idx).unwrap_or("").to_string();
            let chars: Vec<char> = line_text.chars().collect();
            let rows_for_line = self.wrap_layout.physical_rows(line_idx);
            let hl_spans = highlights
                .get(line_idx.saturating_sub(first_line))
                .cloned()
                .unwrap_or_default();
            for sub_row in 0..rows_for_line {
                if phys_row >= draw_height {
                    break;
                }
                self.draw_physical_row(
                    buf,
                    phys_row,
                    line_idx,
                    sub_row,
                    &chars,
                    text_width,
                    &hl_spans,
                    rows_for_line,
                    focused,
                    cursor,
                );
                phys_row += 1;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_physical_row(
        &self,
        buf: &mut dyn Drawable,
        phys_row: u16,
        line_idx: usize,
        sub_row: usize,
        chars: &[char],
        text_width: u16,
        hl_spans: &[HighlightSpan],
        rows_for_line: usize,
        focused: bool,
        cursor: veld_edit::cursor::Cursor,
    ) {
        let is_cur = focused && cursor.line() == line_idx;
        if self.config.show_current_line() && is_cur {
            buf.set_style(StyleId::CURRENT_LINE);
            for x in self.gutter_width..self.gutter_width + text_width {
                buf.put_char(Point::new(x, phys_row), ' ');
            }
        }
        if self.config.show_line_numbers() {
            self.draw_gutter(buf, phys_row, line_idx, sub_row, is_cur);
        }
        let cs = sub_row * (text_width as usize);
        let ce = (cs + text_width as usize).min(chars.len());
        self.draw_line_segment(buf, phys_row, chars, cs, ce, text_width, hl_spans, line_idx, focused);
        if self.config.show_indent_guides() {
            self.draw_indent_guides(buf, phys_row, chars, cs, text_width);
        }
        if let Some(rc) = self.config.show_ruler() {
            let rx = rc.saturating_sub(sat_u16(cs));
            if rx < text_width {
                buf.set_style(StyleId::RULER);
                buf.put_char(Point::new(self.gutter_width + rx, phys_row), '│');
            }
        }
        if self.config.show_invisible_chars() && sub_row == rows_for_line - 1 {
            let ep = chars.len().saturating_sub(cs);
            if sat_u16(ep) < text_width {
                buf.set_style(StyleId::INVISIBLE);
                buf.put_char(Point::new(self.gutter_width + sat_u16(ep), phys_row), '¶');
            }
        }
    }

    fn sync_wrap_layout(&mut self) {
        self.wrap_layout.invalidate_from(0);
    }

    fn get_highlights(&mut self, first: usize, last: usize) -> Vec<Vec<HighlightSpan>> {
        match &mut self.highlighter {
            Some(hl) => hl.highlight_range(self.editor.buffer(), first, last + 1),
            None => Vec::new(),
        }
    }

    fn draw_gutter(&self, buf: &mut dyn Drawable, row: u16, line: usize, sub_row: usize, active: bool) {
        let gw = self.gutter_width;
        if sub_row == 0 {
            let s = if active {
                StyleId::LINE_NUMBER_ACTIVE
            } else {
                StyleId::LINE_NUMBER
            };
            buf.set_style(s);
            buf.print(Point::new(0, row), &format!("{:>w$}", line + 1, w = (gw as usize) - 3));
        }
        buf.set_style(StyleId::BORDER);
        buf.put_char(Point::new(gw - 2, row), '│');
        buf.set_style(StyleId::DEFAULT);
    }

    fn draw_indent_guides(&self, buf: &mut dyn Drawable, row: u16, chars: &[char], col_start: usize, tw_px: u16) {
        let tw = self.config.tab_width() as usize;
        if tw == 0 {
            return;
        }
        let indent = chars.iter().take_while(|c| **c == ' ' || **c == '\t').count();
        let mut col = tw;
        while col < indent {
            if col >= col_start && sat_u16(col - col_start) < tw_px {
                buf.set_style(StyleId::INDENT_GUIDE);
                buf.put_char(Point::new(self.gutter_width + sat_u16(col - col_start), row), '│');
            }
            col += tw;
        }
        buf.set_style(StyleId::DEFAULT);
    }

    pub(super) fn draw_scrollbar(&self, buf: &mut dyn Drawable, col: u16, height: u16, scroll: usize, total: usize) {
        if total == 0 {
            return;
        }
        let h = height as usize;
        let thumb_sz = (h * h / total.max(h)).max(1);
        let thumb_pos = if total <= h {
            0
        } else {
            scroll * (h - thumb_sz) / (total - h)
        };
        for row in 0..height {
            let r = row as usize;
            let s = if r >= thumb_pos && r < thumb_pos + thumb_sz {
                StyleId::SCROLLBAR_THUMB
            } else {
                StyleId::SCROLLBAR
            };
            buf.set_style(s);
            buf.put_char(Point::new(col, row), '│');
        }
        buf.set_style(StyleId::DEFAULT);
    }
}
