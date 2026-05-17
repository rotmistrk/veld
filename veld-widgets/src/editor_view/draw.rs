//! Draw implementation for EditorView.

use veld_core::drawable::Drawable;
use veld_core::geometry::{Point, Size};
use veld_core::style::StyleId;
use veld_edit::highlight::HighlightSpan;

use super::EditorView;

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
                self.draw_line_segment(buf, phys_row, &chars, cs, ce, text_width, &hl_spans, line_idx, focused);
                if self.config.show_indent_guides() {
                    self.draw_indent_guides(buf, phys_row, &chars, cs, text_width);
                }
                if let Some(rc) = self.config.show_ruler() {
                    let rx = rc.saturating_sub(cs as u16);
                    if rx < text_width {
                        buf.set_style(StyleId::RULER);
                        buf.put_char(Point::new(self.gutter_width + rx, phys_row), '│');
                    }
                }
                if self.config.show_invisible_chars() && sub_row == rows_for_line - 1 {
                    let ep = chars.len().saturating_sub(cs);
                    if (ep as u16) < text_width {
                        buf.set_style(StyleId::INVISIBLE);
                        buf.put_char(Point::new(self.gutter_width + ep as u16, phys_row), '¶');
                    }
                }
                phys_row += 1;
            }
        }
        if self.config.show_scrollbar_v() && draw_height > 0 {
            self.draw_scrollbar(buf, w - 1, draw_height, first_line, total_lines);
        }
        if self.command_line_active && h > 0 {
            self.draw_command_line(buf, h - 1, w);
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
            if col >= col_start && ((col - col_start) as u16) < tw_px {
                buf.set_style(StyleId::INDENT_GUIDE);
                buf.put_char(Point::new(self.gutter_width + (col - col_start) as u16, row), '│');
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

    #[allow(clippy::too_many_arguments)]
    fn draw_line_segment(
        &self,
        buf: &mut dyn Drawable,
        row: u16,
        chars: &[char],
        col_start: usize,
        col_end: usize,
        text_width: u16,
        hl_spans: &[HighlightSpan],
        line_idx: usize,
        focused: bool,
    ) {
        let gw = self.gutter_width;
        let sel = self.editor.selection();
        let cursor = self.editor.cursor();
        let invis = self.config.show_invisible_chars();
        for (i, &ch) in chars[col_start..col_end].iter().enumerate() {
            let col = col_start + i;
            let x = gw + i as u16;
            buf.set_style(self.style_for_char(col, line_idx, hl_spans, sel, cursor, focused));
            let display = if invis && ch == ' ' {
                '·'
            } else if invis && ch == '\t' {
                '→'
            } else {
                ch
            };
            buf.put_char(Point::new(x, row), display);
        }
        if focused && cursor.line() == line_idx {
            let cc = cursor.col();
            if cc >= col_start && cc <= col_end {
                let rel = cc - col_start;
                if (rel as u16) < text_width {
                    buf.set_style(StyleId::CURSOR);
                    buf.put_char(Point::new(gw + rel as u16, row), chars.get(cc).copied().unwrap_or(' '));
                }
            }
        }
        buf.set_style(StyleId::DEFAULT);
    }

    fn style_for_char(
        &self,
        col: usize,
        line: usize,
        hl_spans: &[HighlightSpan],
        sel: Option<veld_edit::selection::Selection>,
        _cursor: veld_edit::cursor::Cursor,
        focused: bool,
    ) -> StyleId {
        if let Some(s) = sel {
            let (start, end) = (s.start(), s.end());
            let in_sel = if line > start.line() && line < end.line() {
                true
            } else if line == start.line() && line == end.line() {
                col >= start.col() && col < end.col()
            } else if line == start.line() {
                col >= start.col()
            } else if line == end.line() {
                col < end.col()
            } else {
                false
            };
            if in_sel {
                return StyleId::SELECTION;
            }
        }
        for span in hl_spans {
            if col >= span.start() && col < span.end() {
                return span.style();
            }
        }
        if focused && self.config.show_current_line() && line == self.editor.cursor().line() {
            return StyleId::CURRENT_LINE;
        }
        StyleId::DEFAULT
    }

    fn draw_command_line(&self, buf: &mut dyn Drawable, row: u16, width: u16) {
        buf.set_style(StyleId::DEFAULT);
        let text = format!("{}{}", self.command_line_prompt, self.command_line_input);
        let display: String = text.chars().take(width as usize).collect();
        buf.print(Point::new(0, row), &display);
        let cx = text.chars().count().min(width as usize - 1);
        buf.set_style(StyleId::CURSOR);
        buf.put_char(Point::new(cx as u16, row), ' ');
        buf.set_style(StyleId::DEFAULT);
    }
}
