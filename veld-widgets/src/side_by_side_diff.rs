//! SideBySideDiff — renders old (left) and new (right) with synced scroll.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::{GlyphId, StyleId};

use veld_edit::diff::{DiffLine, DiffModel};

use crate::diff_styles::DiffStyles;
use crate::sat_u16;

/// Side-by-side diff: left=old, right=new, synced scroll, hunk navigation.
pub struct SideBySideDiff {
    model: DiffModel,
    styles: DiffStyles,
    scroll: usize,
}

impl SideBySideDiff {
    pub fn new(model: DiffModel) -> Self {
        Self {
            model,
            styles: DiffStyles::default(),
            scroll: 0,
        }
    }

    pub fn with_styles(mut self, styles: DiffStyles) -> Self {
        self.styles = styles;
        self
    }

    pub fn model(&self) -> &DiffModel {
        &self.model
    }
    pub fn model_mut(&mut self) -> &mut DiffModel {
        &mut self.model
    }

    pub fn next_hunk(&mut self) {
        self.model.next_hunk();
    }
    pub fn prev_hunk(&mut self) {
        self.model.prev_hunk();
    }

    pub fn accept_current(&mut self) -> bool {
        self.model.accept_hunk(self.model.current_hunk()).is_some()
    }

    fn build_sides(&self) -> (Vec<SideLine>, Vec<SideLine>) {
        let mut left = Vec::new();
        let mut right = Vec::new();
        for hunk in self.model.hunks() {
            for dl in hunk.lines() {
                match dl {
                    DiffLine::Context(s) => {
                        left.push(SideLine::Text(s.clone(), StyleId::DEFAULT));
                        right.push(SideLine::Text(s.clone(), StyleId::DEFAULT));
                    }
                    DiffLine::Removed(s) => {
                        left.push(SideLine::Text(s.clone(), self.styles.removed()));
                        right.push(SideLine::Empty);
                    }
                    DiffLine::Added(s) => {
                        left.push(SideLine::Empty);
                        right.push(SideLine::Text(s.clone(), self.styles.added()));
                    }
                }
            }
        }
        if left.is_empty() {
            left.push(SideLine::Text("(no changes)".to_string(), StyleId::DEFAULT));
            right.push(SideLine::Text("(no changes)".to_string(), StyleId::DEFAULT));
        }
        (left, right)
    }
}

enum SideLine {
    Text(String, StyleId),
    Empty,
}

impl LeafContent for SideBySideDiff {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        let (left, right) = self.build_sides();
        let h = size.h() as usize;
        let half_w = (size.w().saturating_sub(1) / 2) as usize;
        let div_x = sat_u16(half_w);
        // Draw divider
        buf.set_style(StyleId::BORDER);
        for y in 0..size.h() {
            buf.put_glyph(Point::new(div_x, y), GlyphId::DIVIDER_VERT);
        }
        // Draw sides
        for row in 0..h {
            let li = self.scroll + row;
            // Left
            if li < left.len() {
                match &left[li] {
                    SideLine::Text(s, style) => {
                        buf.set_style(*style);
                        let t: String = s.chars().take(half_w).collect();
                        buf.print(Point::new(0, sat_u16(row)), &t);
                    }
                    SideLine::Empty => {}
                }
            }
            // Right
            if li < right.len() {
                match &right[li] {
                    SideLine::Text(s, style) => {
                        buf.set_style(*style);
                        let t: String = s.chars().take(half_w).collect();
                        buf.print(Point::new(div_x + 1, sat_u16(row)), &t);
                    }
                    SideLine::Empty => {}
                }
            }
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => match key.code() {
                KeyCode::Char('j') | KeyCode::Down => {
                    self.scroll += 1;
                    HandleResult::Consumed
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    self.scroll = self.scroll.saturating_sub(1);
                    HandleResult::Consumed
                }
                KeyCode::Char(']') | KeyCode::Char('n') => {
                    self.next_hunk();
                    HandleResult::Consumed
                }
                KeyCode::Char('[') | KeyCode::Char('p') => {
                    self.prev_hunk();
                    HandleResult::Consumed
                }
                KeyCode::Char('a') => {
                    self.accept_current();
                    HandleResult::Consumed
                }
                _ => HandleResult::Ignored,
            },
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::new(
            Size::new(40, 5),
            Size::new(u16::MAX, u16::MAX),
            None,
            Stretch::new(1, 1),
        )
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
