//! StatusItemContent — LeafContent extension for status bar items.

use std::any::Any;

use veld_core::leaf::LeafContent;

/// Pending command to emit after event handling.
pub struct PendingEmit {
    command: u16,
    data: Option<Box<dyn Any + Send>>,
}

impl PendingEmit {
    pub fn new(command: u16, data: Option<Box<dyn Any + Send>>) -> Self {
        Self { command, data }
    }

    pub fn command(&self) -> u16 {
        self.command
    }

    pub fn take_data(&mut self) -> Option<Box<dyn Any + Send>> {
        self.data.take()
    }
}

/// Extension of LeafContent for status bar items that can emit commands.
pub trait StatusItemContent: LeafContent {
    /// Take any pending command emission (called by StatusBar after handle_event).
    fn take_pending(&mut self) -> Option<PendingEmit> {
        None
    }
}
