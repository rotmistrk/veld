//! View trait — core UI element interface.

use std::sync::Arc;

use crate::close_result::CloseResult;
use crate::compositable::Compositable;
use crate::event::{Event, HandleResult, ParentHandle, ViewId, ViewOptions};
use crate::geometry::Size;
use crate::layout::SizeHint;

/// Core trait for any element in the view tree.
pub trait View: Send {
    fn id(&self) -> ViewId;

    // --- Drawing ---
    /// Fill own buffer with content (self-only).
    fn draw(&mut self);
    /// Orchestrate: draw self + composite children.
    fn render(&mut self);
    /// Immutable access to rendered output.
    fn contents(&self) -> &dyn Compositable;
    /// Whether this view needs redraw.
    fn dirty(&self) -> bool;

    // --- Sizing ---
    /// Current size.
    fn size(&self) -> Size;
    /// Size constraints for parent's layout.
    fn size_hint(&self) -> SizeHint {
        SizeHint::default()
    }
    /// Parent assigns new size.
    fn resize(&mut self, size: Size);

    // --- Events ---
    /// Handle an incoming event.
    fn handle_event(&mut self, event: &Event) -> HandleResult;
    /// Dispatch options.
    fn options(&self) -> ViewOptions;

    // --- Lifecycle ---
    /// Called when this view gains focus.
    fn select(&mut self) {}
    /// Called when this view loses focus.
    fn unselect(&mut self) {}
    /// Called by parent when child is adopted into a group.
    fn attach(&mut self, parent: Arc<dyn ParentHandle>);
    /// Called when child is removed from a group.
    fn detach(&mut self);

    // --- Metadata ---
    /// Display title (for tab labels, window chrome).
    fn title(&self) -> &str {
        ""
    }
    /// Secondary title (e.g., file path, subtitle).
    fn subtitle(&self) -> &str {
        ""
    }
    /// Lifecycle hook: can this view be closed? Returns false to block close.
    fn can_close(&self) -> CloseResult {
        CloseResult::Close
    }
}
