//! ProgressBar — determinate or indeterminate progress indicator.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::SizeHint;
use veld_core::leaf::LeafContent;
use veld_core::style::{GlyphId, StyleId};

/// Progress display mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProgressMode {
    /// Known completion percentage (0.0–1.0).
    Determinate,
    /// Unknown duration — animated bouncing indicator.
    Indeterminate,
}

/// Single-row progress bar widget.
pub struct ProgressBar {
    mode: ProgressMode,
    progress: f32,
    tick: u16,
}

impl ProgressBar {
    pub fn new() -> Self {
        Self {
            mode: ProgressMode::Determinate,
            progress: 0.0,
            tick: 0,
        }
    }

    pub fn indeterminate() -> Self {
        Self {
            mode: ProgressMode::Indeterminate,
            progress: 0.0,
            tick: 0,
        }
    }

    pub fn set_progress(&mut self, p: f32) {
        self.progress = p.clamp(0.0, 1.0);
    }

    pub fn advance_tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
    }

    pub fn progress(&self) -> f32 {
        self.progress
    }
    pub fn mode(&self) -> ProgressMode {
        self.mode
    }
}

impl Default for ProgressBar {
    fn default() -> Self {
        Self::new()
    }
}

impl LeafContent for ProgressBar {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        let w = size.w();
        if w == 0 {
            return;
        }

        match self.mode {
            ProgressMode::Determinate => {
                let filled = {
                    let f = (self.progress * w as f32).clamp(0.0, w as f32);
                    // SAFETY: clamped to [0, w] which fits u16
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    {
                        f as u16
                    }
                };
                for col in 0..w {
                    buf.set_style(if col < filled {
                        StyleId::SELECTION
                    } else {
                        StyleId::DEFAULT
                    });
                    buf.put_glyph(Point::new(col, 0), GlyphId::PROGRESS);
                }
            }
            ProgressMode::Indeterminate => {
                let pos = self.tick % w;
                let bar_w = 3.min(w);
                for col in 0..w {
                    let in_bar = col >= pos && col < pos + bar_w;
                    buf.set_style(if in_bar {
                        StyleId::SELECTION
                    } else {
                        StyleId::DEFAULT
                    });
                    buf.put_glyph(Point::new(col, 0), GlyphId::PROGRESS);
                }
            }
        }
    }

    fn handle_event(&mut self, _event: &Event) -> HandleResult {
        HandleResult::Ignored
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::default()
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::default()
    }
}
