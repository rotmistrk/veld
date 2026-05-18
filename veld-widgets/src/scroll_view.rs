//! ScrollView — viewport wrapper with vertical scrollbar.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use crate::sat_u16;
use crate::scroll_content::ScrollContent;

/// A LeafContent that wraps a ScrollContent and provides vertical scrolling with a scrollbar.
pub struct ScrollView {
    content: Box<dyn ScrollContent>,
    scroll_y: usize,
}

impl ScrollView {
    pub fn new(content: Box<dyn ScrollContent>) -> Self {
        Self { content, scroll_y: 0 }
    }

    pub fn scroll_y(&self) -> usize {
        self.scroll_y
    }

    pub fn set_scroll_y(&mut self, y: usize) {
        let max = self.max_scroll();
        self.scroll_y = y.min(max);
    }

    pub fn scroll_up(&mut self, lines: usize) {
        self.scroll_y = self.scroll_y.saturating_sub(lines);
    }

    pub fn scroll_down(&mut self, lines: usize, viewport_h: usize) {
        let max = self.content.line_count().saturating_sub(viewport_h);
        self.scroll_y = (self.scroll_y + lines).min(max);
    }

    pub fn content(&self) -> &dyn ScrollContent {
        self.content.as_ref()
    }

    pub fn content_mut(&mut self) -> &mut dyn ScrollContent {
        self.content.as_mut()
    }

    fn max_scroll(&self) -> usize {
        // Without knowing viewport, use line_count as upper bound
        self.content.line_count()
    }

    fn draw_scrollbar(&self, buf: &mut dyn Drawable, viewport_h: u16, bar_x: u16) {
        let total = self.content.line_count();
        let vh = viewport_h as usize;
        if total <= vh {
            return;
        }
        buf.set_style(StyleId::SCROLLBAR);
        for y in 0..viewport_h {
            buf.put_char(Point::new(bar_x, y), '░');
        }
        let thumb_size = ((vh * vh) / total).max(1).min(vh);
        let max_scroll = total.saturating_sub(vh);
        let thumb_pos = if max_scroll > 0 {
            (self.scroll_y * (vh - thumb_size)) / max_scroll
        } else {
            0
        };
        buf.set_style(StyleId::SCROLLBAR_THUMB);
        for i in 0..thumb_size {
            let y = (thumb_pos + i).min(vh - 1);
            buf.put_char(Point::new(bar_x, sat_u16(y)), '█');
        }
    }
}

impl LeafContent for ScrollView {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        let vh = size.h() as usize;
        let total = self.content.line_count();
        let has_scrollbar = total > vh;
        let text_w = if has_scrollbar {
            size.w().saturating_sub(1)
        } else {
            size.w()
        };
        buf.set_style(StyleId::DEFAULT);
        for i in 0..vh {
            let line_idx = self.scroll_y + i;
            if line_idx < total {
                let line = self.content.render_line(line_idx);
                let display: String = line.chars().take(text_w as usize).collect();
                buf.print(Point::new(0, sat_u16(i)), &display);
            }
        }
        if has_scrollbar {
            self.draw_scrollbar(buf, size.h(), size.w() - 1);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        if let Event::Key(k) = event {
            if !k.modifiers().ctrl() && !k.modifiers().alt() {
                match k.code() {
                    KeyCode::Up => {
                        self.scroll_up(1);
                        return HandleResult::Consumed;
                    }
                    KeyCode::Down => {
                        // Use a reasonable default viewport; actual clamp happens in draw
                        self.scroll_y += 1;
                        let max = self.content.line_count().saturating_sub(1);
                        self.scroll_y = self.scroll_y.min(max);
                        return HandleResult::Consumed;
                    }
                    KeyCode::PageUp => {
                        self.scroll_up(10);
                        return HandleResult::Consumed;
                    }
                    KeyCode::PageDown => {
                        self.scroll_y += 10;
                        let max = self.content.line_count().saturating_sub(1);
                        self.scroll_y = self.scroll_y.min(max);
                        return HandleResult::Consumed;
                    }
                    KeyCode::Home => {
                        self.scroll_y = 0;
                        return HandleResult::Consumed;
                    }
                    KeyCode::End => {
                        self.scroll_y = self.max_scroll();
                        return HandleResult::Consumed;
                    }
                    _ => {}
                }
            }
        }
        HandleResult::Ignored
    }

    fn size_hint(&self) -> SizeHint {
        let h = sat_u16(self.content.line_count());
        SizeHint::new(Size::new(1, 1), Size::new(40, h.min(20)), None, Stretch::new(1, 1))
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
