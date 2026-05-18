//! ClockItem — time display updated on tick.

use veld_core::event::Event;

use crate::gravity::Gravity;
use crate::status_action::StatusAction;
use crate::status_item::StatusItem;

/// Displays current time, updated every N ticks.
pub struct ClockItem {
    text: String,
    gravity: Gravity,
    interval: u16,
    counter: u16,
    format_fn: fn() -> String,
}

impl ClockItem {
    pub fn new(interval: u16) -> Self {
        Self {
            text: String::new(),
            gravity: Gravity::Right,
            interval,
            counter: 0,
            format_fn: default_time_format,
        }
    }

    pub fn gravity(mut self, g: Gravity) -> Self {
        self.gravity = g;
        self
    }

    pub fn with_format(mut self, f: fn() -> String) -> Self {
        self.format_fn = f;
        self
    }
}

impl StatusItem for ClockItem {
    fn label(&self) -> &str {
        &self.text
    }
    fn gravity(&self) -> Gravity {
        self.gravity
    }

    fn handle_event(&mut self, _event: &Event) -> StatusAction {
        StatusAction::Ignored
    }

    fn tick(&mut self) {
        self.counter += 1;
        if self.counter >= self.interval {
            self.counter = 0;
            self.text = (self.format_fn)();
        }
    }
}

fn default_time_format() -> String {
    // Simple HH:MM — no external crate needed
    let now = std::time::SystemTime::now();
    let secs = now
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let hours = (secs / 3600) % 24;
    let minutes = (secs / 60) % 60;
    format!("{hours:02}:{minutes:02}")
}
