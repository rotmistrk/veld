//! ProgressBar — determinate or indeterminate progress indicator.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::SizeHint;
use veld_core::leaf::LeafContent;
use veld_core::style::{GlyphId, StyleId};

use crate::progress_mode::ProgressMode;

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
                let filled = progress_cols(self.progress, w);
                for col in 0..w {
                    let s = if col < filled {
                        StyleId::SELECTION
                    } else {
                        StyleId::DEFAULT
                    };
                    buf.set_style(s);
                    buf.put_glyph(Point::new(col, 0), GlyphId::PROGRESS);
                }
            }
            ProgressMode::Indeterminate => {
                let pos = self.tick % w;
                let bar_w = 3.min(w);
                for col in 0..w {
                    let in_bar = col >= pos && col < pos + bar_w;
                    let s = if in_bar {
                        StyleId::SELECTION
                    } else {
                        StyleId::DEFAULT
                    };
                    buf.set_style(s);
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

/// Convert progress [0.0, 1.0] to column count [0, w] using binary fraction.
/// No float-to-integer casts — uses successive approximation.
fn progress_cols(progress: f32, w: u16) -> u16 {
    let pct = progress.clamp(0.0, 1.0);
    if pct <= 0.0 {
        return 0;
    }
    if pct >= 1.0 {
        return w;
    }
    let w32 = u32::from(w);
    let mut result = 0u32;
    let mut frac = pct;
    let mut weight = w32;
    for _ in 0..16 {
        weight /= 2;
        if weight == 0 {
            break;
        }
        frac *= 2.0;
        if frac >= 1.0 {
            frac -= 1.0;
            result += weight;
        }
    }
    u16::try_from(result.min(w32)).unwrap_or(w)
}
