//! Backend trait — terminal/display I/O.

use std::time::Duration;

use veld_core::compositable::Compositable;
use veld_core::event::Event;

/// Backend trait — consumed by the program loop.
pub trait Backend: Send {
    fn enter(&mut self);
    fn leave(&mut self);
    fn size(&self) -> (u16, u16);
    fn flush(&mut self, output: &dyn Compositable);
    fn poll_event(&mut self, timeout: Duration) -> Option<Event>;
    fn invalidate(&mut self);
    fn supports_graphics(&self) -> bool {
        false
    }
}
