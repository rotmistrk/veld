//! Draw implementation for EditorView.

use veld_core::drawable::Drawable;
use veld_core::geometry::{Point, Size};
use veld_core::style::StyleId;
use veld_edit::highlight::HighlightSpan;

use super::EditorView;

impl EditorView {
    pub(super) fn draw_impl(&mut self, buf: &mut dyn Drawable, size: Size, focused: bool) {
        let w = size.w();
        let h = size.h();
        if w == 0 || h == 0 {
            return;
        }
        self.gutter_width = self.compute_gutter_width();
        self.viewport.set_size(w, h);
        let text_width = w.saturating_sub(self.gutter_width);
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
        let _scroll_row = self.wrap_layout.first_row_of_line(first_line);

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
                // Gutter
                if self.show_line_numbers {
                    self.draw_gutter(buf, phys_row, line_idx, sub_row);
                }
                // Text
                let col_start = sub_row * (text_width as usize);
                let col_end = (col_start + text_width as usize).min(chars.len());
                self.draw_line_segment(
                    buf, phys_row, &chars, col_start, col_end, text_width, &hl_spans, line_idx, focused,
                );
                phys_row += 1;
            }
        }

        // Command line
        if self.command_line_active && h > 0 {
            self.draw_command_line(buf, h - 1, w);
        }
    }

    fn sync_wrap_layout(&mut self) {
        let lc = self.editor.buffer().line_count();
        self.wrap_layout.invalidate_from(0);
        // For NoWrapLayout, invalidate_from is a no-op but we need line count.
        // We rely on the trait; for NoWrap the total_physical_rows == line_count.
        let _ = lc;
    }

    fn get_highlights(&mut self, first: usize, last: usize) -> Vec<Vec<HighlightSpan>> {
        match &mut self.highlighter {
            Some(hl) => hl.highlight_range(self.editor.buffer(), first, last + 1),
            None => Vec::new(),
        }
    }

    fn draw_gutter(&self, buf: &mut dyn Drawable, row: u16, line: usize, sub_row: usize) {
        let gw = self.gutter_width;
        if sub_row == 0 {
            buf.set_style(StyleId::DEFAULT);
            let num = format!("{:>width$}", line + 1, width = (gw as usize) - 3);
            buf.print(Point::new(0, row), &num);
            buf.set_style(StyleId::BORDER);
            buf.put_char(Point::new(gw - 2, row), '│');
            buf.set_style(StyleId::DEFAULT);
        } else {
            buf.set_style(StyleId::BORDER);
            buf.put_char(Point::new(gw - 2, row), '│');
            buf.set_style(StyleId::DEFAULT);
        }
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

        for (i, &ch) in chars[col_start..col_end].iter().enumerate() {
            let col = col_start + i;
            let x = gw + i as u16;
            let style = self.style_for_char(col, line_idx, hl_spans, sel, cursor, focused);
            buf.set_style(style);
            buf.put_char(Point::new(x, row), ch);
        }

        // Draw cursor on empty position or at end of line
        if focused && cursor.line() == line_idx {
            let cursor_col = cursor.col();
            if cursor_col >= col_start && cursor_col <= col_end {
                let rel = cursor_col - col_start;
                if (rel as u16) < text_width {
                    let x = gw + rel as u16;
                    buf.set_style(StyleId::CURSOR);
                    let ch = chars.get(cursor_col).copied().unwrap_or(' ');
                    buf.put_char(Point::new(x, row), ch);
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
        _focused: bool,
    ) -> StyleId {
        // Selection takes priority
        if let Some(s) = sel {
            let start = s.start();
            let end = s.end();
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
        // Highlight spans (byte-offset based, but we treat as char offsets here)
        for span in hl_spans {
            if col >= span.start() && col < span.end() {
                return span.style();
            }
        }
        StyleId::DEFAULT
    }

    fn draw_command_line(&self, buf: &mut dyn Drawable, row: u16, width: u16) {
        buf.set_style(StyleId::DEFAULT);
        let prompt = &self.command_line_prompt;
        let input = &self.command_line_input;
        let text = format!("{prompt}{input}");
        let display: String = text.chars().take(width as usize).collect();
        buf.print(Point::new(0, row), &display);
        // Cursor on command line
        let cursor_x = (prompt.chars().count() + input.chars().count()).min(width as usize - 1);
        buf.set_style(StyleId::CURSOR);
        buf.put_char(Point::new(cursor_x as u16, row), ' ');
        buf.set_style(StyleId::DEFAULT);
    }
}
