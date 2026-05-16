//! Leaf<C> — generic leaf view. Implements View once for all leaf widgets.

use std::sync::Arc;

use crate::buffer::Buffer;
use crate::compositable::Compositable;
use crate::drawable::Drawable;
use crate::event::{Event, HandleResult, ParentHandle, ViewId, ViewOptions};
use crate::geometry::Size;
use crate::layout::SizeHint;
use crate::theme::Theme;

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

/// Generic leaf view — implements View once, no macros.
pub struct Leaf<C: LeafContent> {
    id: ViewId,
    content: C,
    buffer: Buffer,
    size: Size,
    dirty: bool,
    focused: bool,
    parent: Option<Arc<dyn ParentHandle>>,
}

impl<C: LeafContent> Leaf<C> {
    pub fn new(content: C, theme: Arc<dyn Theme>) -> Self {
        Self {
            id: ViewId::new(),
            content,
            buffer: Buffer::new(0, 0, theme),
            size: Size::default(),
            dirty: true,
            focused: false,
            parent: None,
        }
    }

    pub fn content(&self) -> &C {
        &self.content
    }

    pub fn content_mut(&mut self) -> &mut C {
        self.mark_dirty();
        &mut self.content
    }

    fn mark_dirty(&mut self) {
        if !self.dirty {
            self.dirty = true;
            if let Some(p) = &self.parent {
                p.mark_dirty();
            }
        }
    }
}

impl<C: LeafContent> crate::view::View for Leaf<C> {
    fn id(&self) -> ViewId {
        self.id
    }

    fn draw(&mut self) {
        self.content.draw(&mut self.buffer, self.size, self.focused);
    }

    fn render(&mut self) {
        if self.dirty {
            self.draw();
            self.dirty = false;
        }
    }

    fn contents(&self) -> &dyn Compositable {
        &self.buffer
    }

    fn dirty(&self) -> bool {
        self.dirty
    }

    fn size(&self) -> Size {
        self.size
    }

    fn size_hint(&self) -> SizeHint {
        self.content.size_hint()
    }

    fn resize(&mut self, size: Size) {
        if self.size != size {
            self.size = size;
            self.buffer.resize(size);
            self.mark_dirty();
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        self.content.handle_event(event)
    }

    fn options(&self) -> ViewOptions {
        self.content.options()
    }

    fn select(&mut self) {
        self.focused = true;
        self.mark_dirty();
    }

    fn unselect(&mut self) {
        self.focused = false;
        self.mark_dirty();
    }

    fn attach(&mut self, parent: Arc<dyn ParentHandle>) {
        self.parent = Some(parent);
    }

    fn detach(&mut self) {
        self.parent = None;
    }
}
