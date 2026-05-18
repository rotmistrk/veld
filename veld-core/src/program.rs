//! Program — command dispatch context (migration compat).

use std::any::Any;

use crate::event_sink::EventSink;
use crate::view::View;

/// Context passed to command handlers.
pub struct CommandContext<'a> {
    command: u16,
    data: &'a Option<Box<dyn Any + Send>>,
    sink: &'a EventSink,
    desktop: &'a mut dyn View,
}

impl<'a> CommandContext<'a> {
    pub fn new(
        command: u16,
        data: &'a Option<Box<dyn Any + Send>>,
        sink: &'a EventSink,
        desktop: &'a mut dyn View,
    ) -> Self {
        Self {
            command,
            data,
            sink,
            desktop,
        }
    }

    pub fn command(&self) -> u16 {
        self.command
    }
    pub fn data(&self) -> &Option<Box<dyn Any + Send>> {
        self.data
    }
    pub fn sink(&self) -> &EventSink {
        self.sink
    }
    pub fn desktop(&mut self) -> &mut dyn View {
        self.desktop
    }
}
