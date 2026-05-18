//! StatusItem — trait for items composable in the StatusBar.

use veld_core::drawable::Drawable;
use veld_core::event::Event;
use veld_core::style::StyleId;

use crate::gravity::Gravity;
use crate::status_action::StatusAction;

/// A composable status bar item.
pub trait StatusItem: Send {
    /// Current display text. Empty = hidden.
    fn label(&self) -> &str;

    /// Configured alignment.
    fn gravity(&self) -> Gravity;

    /// Style for rendering the label.
    fn style_id(&self) -> StyleId {
        StyleId::DEFAULT
    }

    /// Handle an event. Called by StatusBar.
    fn handle_event(&mut self, event: &Event) -> StatusAction;

    /// Periodic update (clock, spinner, message timeout).
    fn tick(&mut self) {}

    /// Whether this item is currently in exclusive mode.
    fn is_exclusive(&self) -> bool {
        false
    }

    /// Draw exclusive content (full bar width). Only called when exclusive.
    fn draw_exclusive(&mut self, _buf: &mut dyn Drawable, _width: u16) {}
}
