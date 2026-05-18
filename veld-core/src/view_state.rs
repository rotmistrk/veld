//! ViewState — common view state (migration compat from TXV).
//!
//! Embed in views and use delegate_view_state! to implement View trait methods.

use std::any::Any;
use std::sync::Arc;

use crate::buffer::Buffer;
use crate::event::{ParentHandle, ViewId, ViewOptions};
use crate::event_sink::EventSink;
use crate::geometry::{Rect, Size};

/// Common view state — embed in every view.
pub struct ViewState {
    id: ViewId,
    bounds: Rect,
    options: ViewOptions,
    dirty: bool,
    focused: bool,
    title: String,
    buf: Buffer,
    sink: Option<EventSink>,
    parent: Option<Arc<dyn ParentHandle>>,
}

impl ViewState {
    pub fn new(options: ViewOptions) -> Self {
        Self {
            id: ViewId::new(),
            bounds: Rect::default(),
            options,
            dirty: true,
            focused: false,
            title: String::new(),
            buf: Buffer::default(),
            sink: None,
            parent: None,
        }
    }

    pub fn id(&self) -> ViewId {
        self.id
    }
    pub fn bounds(&self) -> Rect {
        self.bounds
    }
    pub fn options(&self) -> ViewOptions {
        self.options
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn set_title(&mut self, t: impl Into<String>) {
        self.title = t.into();
    }
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
    pub fn is_focused(&self) -> bool {
        self.focused
    }
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }
    pub fn mark_redrawn(&mut self) {
        self.dirty = false;
    }
    pub fn set_focused(&mut self, f: bool) {
        self.focused = f;
    }
    pub fn size(&self) -> Size {
        Size::new(self.bounds.w(), self.bounds.h())
    }

    pub fn set_bounds(&mut self, r: Rect) {
        if self.bounds != r {
            self.bounds = r;
            self.buf = Buffer::new(r.w(), r.h(), std::sync::Arc::new(crate::theme::BasicTheme::default()));
            self.dirty = true;
        }
    }

    pub fn resize(&mut self, size: Size) {
        let r = Rect::new(self.bounds.x(), self.bounds.y(), size.w(), size.h());
        self.set_bounds(r);
    }

    pub fn buffer(&self) -> &Buffer {
        &self.buf
    }
    pub fn buffer_mut(&mut self) -> &mut Buffer {
        &mut self.buf
    }

    pub fn set_sink(&mut self, sink: EventSink) {
        self.sink = Some(sink);
    }
    pub fn sink(&self) -> Option<&EventSink> {
        self.sink.as_ref()
    }

    pub fn put_event(&self, event: crate::event::Event) {
        if let Some(s) = &self.sink {
            s.push(event);
        }
    }

    pub fn put_command(&self, id: u16, data: Option<Box<dyn Any + Send>>) {
        self.put_event(crate::event::Event::Command { id, data });
    }

    pub fn attach(&mut self, parent: Arc<dyn ParentHandle>) {
        self.parent = Some(parent);
    }

    pub fn detach(&mut self) {
        self.parent = None;
    }
}

impl Default for ViewState {
    fn default() -> Self {
        Self::new(ViewOptions::focusable())
    }
}
