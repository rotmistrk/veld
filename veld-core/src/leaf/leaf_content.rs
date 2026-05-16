use crate::drawable::Drawable;
use crate::event::{Event, HandleResult, ViewOptions};
use crate::geometry::Size;
use crate::layout::SizeHint;

/// User implements this for leaf widget content.
pub trait LeafContent: Send {
    /// Draw content into buffer via Drawable API.
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, focused: bool);
    /// Handle an incoming event.
    fn handle_event(&mut self, event: &Event) -> HandleResult;
    /// Size constraints.
    fn size_hint(&self) -> SizeHint {
        SizeHint::default()
    }
    /// View options (default: focusable).
    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
