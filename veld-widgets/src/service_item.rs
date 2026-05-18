//! ServiceItem — status indicator with spinner/progress for background services.

use veld_core::event::Event;
use veld_core::style::StyleId;

use crate::gravity::Gravity;
use crate::service_state::ServiceState;
use crate::status_action::StatusAction;
use crate::status_item::StatusItem;

/// Displays service status with spinner/progress.
/// After a configurable threshold, shows elapsed time next to the spinner.
pub struct ServiceItem {
    name: String,
    state: ServiceState,
    gravity: Gravity,
    tick_counter: u8,
    elapsed_ticks: u32,
    elapsed_threshold: u32,
    cached_label: String,
}

const SPINNER_FRAMES: &[char] = &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
const DEFAULT_THRESHOLD_TICKS: u32 = 10;

impl ServiceItem {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            state: ServiceState::Idle,
            gravity: Gravity::Right,
            tick_counter: 0,
            elapsed_ticks: 0,
            elapsed_threshold: DEFAULT_THRESHOLD_TICKS,
            cached_label: String::new(),
        }
    }

    pub fn gravity(mut self, g: Gravity) -> Self {
        self.gravity = g;
        self
    }

    /// Set the tick count after which elapsed time is shown (default: 10).
    pub fn elapsed_after(mut self, ticks: u32) -> Self {
        self.elapsed_threshold = ticks;
        self
    }

    pub fn set_state(&mut self, state: ServiceState) {
        self.state = state;
        self.elapsed_ticks = 0;
        self.refresh_label();
    }

    pub fn state(&self) -> ServiceState {
        self.state
    }

    fn refresh_label(&mut self) {
        self.cached_label = match self.state {
            ServiceState::Idle => String::new(),
            ServiceState::Starting => self.format_starting(),
            ServiceState::Ready => format!("{} ✓", self.name),
            ServiceState::Error => format!("{} ✗", self.name),
            ServiceState::Progress(pct) => format!("{} {}%", self.name, pct.min(100)),
        };
    }

    fn format_starting(&self) -> String {
        let idx = self.tick_counter as usize % SPINNER_FRAMES.len();
        let frame = SPINNER_FRAMES[idx];
        if self.elapsed_ticks < self.elapsed_threshold {
            format!("{} {}", self.name, frame)
        } else {
            let elapsed = format_elapsed(self.elapsed_ticks);
            format!("{} {} {}", self.name, frame, elapsed)
        }
    }
}

fn format_elapsed(ticks: u32) -> String {
    if ticks < 60 {
        format!("{}s", ticks)
    } else {
        format!("{}m", ticks / 60)
    }
}

impl StatusItem for ServiceItem {
    fn label(&self) -> &str {
        &self.cached_label
    }
    fn gravity(&self) -> Gravity {
        self.gravity
    }

    fn style_id(&self) -> StyleId {
        match self.state {
            ServiceState::Error => StyleId(3),
            _ => StyleId::DEFAULT,
        }
    }

    fn handle_event(&mut self, _event: &Event) -> StatusAction {
        StatusAction::Ignored
    }

    fn tick(&mut self) {
        if self.state == ServiceState::Starting {
            self.tick_counter = self.tick_counter.wrapping_add(1);
            self.elapsed_ticks = self.elapsed_ticks.saturating_add(1);
            self.refresh_label();
        }
    }
}
