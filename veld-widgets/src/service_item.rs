//! ServiceItem — background service status indicator with spinner.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;

use crate::sat_u16;
use crate::service_state::ServiceState;
use crate::status_item_content::StatusItemContent;

/// Status indicator for a background service (LSP, build, etc.).
pub struct ServiceItem {
    name: String,
    state: ServiceState,
    spinner_frame: u8,
    elapsed_secs: u16,
    threshold_secs: u16,
}

impl ServiceItem {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            state: ServiceState::Idle,
            spinner_frame: 0,
            elapsed_secs: 0,
            threshold_secs: 3,
        }
    }

    pub fn set_state(&mut self, state: ServiceState) {
        self.state = state;
        if matches!(state, ServiceState::Starting) {
            self.elapsed_secs = 0;
            self.spinner_frame = 0;
        }
    }

    fn label(&self) -> String {
        match self.state {
            ServiceState::Idle => String::new(),
            ServiceState::Starting => {
                let frames = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
                let ch = frames[self.spinner_frame as usize % frames.len()];
                if self.elapsed_secs >= self.threshold_secs {
                    format!("{ch} {} {}s", self.name, self.elapsed_secs)
                } else {
                    format!("{ch} {}", self.name)
                }
            }
            ServiceState::Ready => format!("✓ {}", self.name),
            ServiceState::Error => format!("✗ {}", self.name),
            ServiceState::Progress(pct) => format!("{} {}%", self.name, pct),
        }
    }
}

impl LeafContent for ServiceItem {
    fn draw(&mut self, buf: &mut dyn Drawable, _size: Size, _focused: bool) {
        let text = self.label();
        if !text.is_empty() {
            buf.print(Point::new(0, 0), &text);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        if matches!(event, Event::Tick) && matches!(self.state, ServiceState::Starting) {
            self.spinner_frame = self.spinner_frame.wrapping_add(1);
            self.elapsed_secs += 1;
        }
        HandleResult::Ignored
    }

    fn size_hint(&self) -> SizeHint {
        let w = sat_u16(self.label().len());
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

impl StatusItemContent for ServiceItem {}
