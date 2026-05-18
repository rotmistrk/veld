//! SplitContainer — GroupChrome that divides space into two panes.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode};
use veld_core::geometry::{Point, Size};
use veld_core::group_chrome::{ChildSlot, GroupChrome};
use veld_core::style::StyleId;

use crate::split_dir::SplitDir;

/// GroupChrome that splits space into two panes with a resizable divider.
pub struct SplitContainer {
    direction: SplitDir,
    ratio: f32,
    min_size: u16,
    divider_style: StyleId,
}

impl SplitContainer {
    pub fn horizontal() -> Self {
        Self {
            direction: SplitDir::Horizontal,
            ratio: 0.5,
            min_size: 3,
            divider_style: StyleId::BORDER,
        }
    }

    pub fn vertical() -> Self {
        Self {
            direction: SplitDir::Vertical,
            ratio: 0.5,
            min_size: 3,
            divider_style: StyleId::BORDER,
        }
    }

    pub fn with_ratio(mut self, ratio: f32) -> Self {
        self.ratio = ratio.clamp(0.1, 0.9);
        self
    }

    pub fn with_min_size(mut self, min: u16) -> Self {
        self.min_size = min;
        self
    }

    pub fn direction(&self) -> SplitDir {
        self.direction
    }

    pub fn ratio(&self) -> f32 {
        self.ratio
    }

    pub fn set_ratio(&mut self, ratio: f32) {
        self.ratio = ratio.clamp(0.1, 0.9);
    }

    pub fn toggle_direction(&mut self) {
        self.direction = match self.direction {
            SplitDir::Horizontal => SplitDir::Vertical,
            SplitDir::Vertical => SplitDir::Horizontal,
        };
    }

    /// Compute sizes for two panes given total size.
    pub fn pane_sizes(&self, total: Size) -> (Size, Size) {
        match self.direction {
            SplitDir::Vertical => {
                let total_w = total.w().saturating_sub(1); // 1 col for divider
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let left_w = ((total_w as f32) * self.ratio) as u16;
                let left_w = left_w.max(self.min_size).min(total_w.saturating_sub(self.min_size));
                let right_w = total_w.saturating_sub(left_w);
                (Size::new(left_w, total.h()), Size::new(right_w, total.h()))
            }
            SplitDir::Horizontal => {
                let total_h = total.h().saturating_sub(1); // 1 row for divider
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let top_h = ((total_h as f32) * self.ratio) as u16;
                let top_h = top_h.max(self.min_size).min(total_h.saturating_sub(self.min_size));
                let bot_h = total_h.saturating_sub(top_h);
                (Size::new(total.w(), top_h), Size::new(total.w(), bot_h))
            }
        }
    }

    /// Compute origins for two panes given total size.
    pub fn pane_origins(&self, total: Size) -> (Point, Point) {
        let (s1, _) = self.pane_sizes(total);
        match self.direction {
            SplitDir::Vertical => (Point::new(0, 0), Point::new(s1.w() + 1, 0)),
            SplitDir::Horizontal => (Point::new(0, 0), Point::new(0, s1.h() + 1)),
        }
    }

    fn grow(&mut self) {
        self.ratio = (self.ratio + 0.05).min(0.9);
    }

    fn shrink(&mut self) {
        self.ratio = (self.ratio - 0.05).max(0.1);
    }
}

impl GroupChrome for SplitContainer {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _slots: &[ChildSlot], _focused_idx: usize) {
        buf.set_style(self.divider_style);
        let (s1, _) = self.pane_sizes(size);
        match self.direction {
            SplitDir::Vertical => {
                let x = s1.w();
                for y in 0..size.h() {
                    buf.put_char(Point::new(x, y), '│');
                }
            }
            SplitDir::Horizontal => {
                let y = s1.h();
                for x in 0..size.w() {
                    buf.put_char(Point::new(x, y), '─');
                }
            }
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        if let Event::Key(key) = event {
            if key.modifiers().ctrl() && key.modifiers().alt() {
                match key.code() {
                    KeyCode::Right | KeyCode::Down => {
                        self.grow();
                        HandleResult::Consumed
                    }
                    KeyCode::Left | KeyCode::Up => {
                        self.shrink();
                        HandleResult::Consumed
                    }
                    _ => HandleResult::Ignored,
                }
            } else {
                HandleResult::Ignored
            }
        } else {
            HandleResult::Ignored
        }
    }
}
