//! ClockItem — time display updated on tick.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;

use crate::sat_u16;
use crate::status_item_content::StatusItemContent;

/// Displays current time, updated every N ticks.
pub struct ClockItem {
    text: String,
    interval: u16,
    counter: u16,
    format_fn: fn() -> String,
}

impl ClockItem {
    pub fn new(interval: u16) -> Self {
        Self {
            text: String::new(),
            interval,
            counter: 0,
            format_fn: default_time_format,
        }
    }

    pub fn with_format(mut self, f: fn() -> String) -> Self {
        self.format_fn = f;
        self
    }
}

impl LeafContent for ClockItem {
    fn draw(&mut self, buf: &mut dyn Drawable, _size: Size, _focused: bool) {
        if !self.text.is_empty() {
            buf.print(Point::new(0, 0), &self.text);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        if matches!(event, Event::Tick) {
            self.counter += 1;
            if self.counter >= self.interval {
                self.counter = 0;
                self.text = (self.format_fn)();
            }
        }
        HandleResult::Ignored
    }

    fn size_hint(&self) -> SizeHint {
        let w = sat_u16(self.text.len());
        SizeHint::new(
            Size::new(w, 1),
            Size::new(w, 1),
            Some(Size::new(w, 1)),
            Stretch::default(),
        )
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::new(false, false, false, false)
    }
}

impl StatusItemContent for ClockItem {}

fn default_time_format() -> String {
    let now = std::time::SystemTime::now();
    let secs = now
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let hours = (secs / 3600) % 24;
    let minutes = (secs / 60) % 60;
    format!("{hours:02}:{minutes:02}")
}
