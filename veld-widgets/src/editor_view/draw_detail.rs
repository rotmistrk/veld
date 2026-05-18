//! Detail drawing helpers for EditorView (line segments, styling, command line).

use veld_core::drawable::Drawable;
use veld_core::geometry::Point;
use veld_core::style::StyleId;
use veld_edit::highlight::HighlightSpan;

use super::EditorView;
use crate::sat_u16;

impl EditorView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_line_segment(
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
            let x = gw + sat_u16(i);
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
        self.draw_cursor_at(buf, row, chars, col_start, col_end, text_width, line_idx, focused);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_cursor_at(
        &self,
        buf: &mut dyn Drawable,
        row: u16,
        chars: &[char],
        col_start: usize,
        col_end: usize,
        text_width: u16,
        line_idx: usize,
        focused: bool,
    ) {
        let cursor = self.editor.cursor();
        if focused && cursor.line() == line_idx {
            let cc = cursor.col();
            if cc >= col_start && cc <= col_end {
                let rel = cc - col_start;
                if sat_u16(rel) < text_width {
                    buf.set_style(StyleId::CURSOR);
                    buf.put_char(
                        Point::new(self.gutter_width + sat_u16(rel), row),
                        chars.get(cc).copied().unwrap_or(' '),
                    );
                }
            }
        }
        buf.set_style(StyleId::DEFAULT);
    }

    pub(super) fn style_for_char(
        &self,
        col: usize,
        line: usize,
        hl_spans: &[HighlightSpan],
        sel: Option<veld_edit::selection::Selection>,
        _cursor: veld_edit::cursor::Cursor,
        focused: bool,
    ) -> StyleId {
        if let Some(s) = sel {
            if self.is_in_selection(col, line, s) {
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

    fn is_in_selection(&self, col: usize, line: usize, s: veld_edit::selection::Selection) -> bool {
        let (start, end) = (s.start(), s.end());
        if line > start.line() && line < end.line() {
            true
        } else if line == start.line() && line == end.line() {
            col >= start.col() && col < end.col()
        } else if line == start.line() {
            col >= start.col()
        } else if line == end.line() {
            col < end.col()
        } else {
            false
        }
    }

    pub(super) fn draw_command_line(&self, buf: &mut dyn Drawable, row: u16, width: u16) {
        buf.set_style(StyleId::DEFAULT);
        let text = format!("{}{}", self.command_line_prompt, self.command_line_input);
        let display: String = text.chars().take(width as usize).collect();
        buf.print(Point::new(0, row), &display);
        let cx = text.chars().count().min(width as usize - 1);
        buf.set_style(StyleId::CURSOR);
        buf.put_char(Point::new(sat_u16(cx), row), ' ');
        buf.set_style(StyleId::DEFAULT);
    }
}
