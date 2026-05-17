use crate::compositable::Compositable;
use crate::event::{Event, HandleResult, ViewId, ViewOptions};
use crate::geometry::{Point, Size};
use crate::layout::SizeHint;
use crate::view::View;

/// Associated data for a child in a group.
/// Chrome sees read-only accessors. Only GroupCore mutates internals.
pub struct ChildSlot {
    origin: Point,
    z_order: i16,
    child: Box<dyn View>,
}

impl ChildSlot {
    pub(crate) fn new(origin: Point, z_order: i16, child: Box<dyn View>) -> Self {
        Self { origin, z_order, child }
    }

    // ─── Read-only accessors (available to chrome) ──────

    pub fn origin(&self) -> Point {
        self.origin
    }

    pub fn z_order(&self) -> i16 {
        self.z_order
    }

    pub fn child_size(&self) -> Size {
        self.child.size()
    }

    pub fn child_id(&self) -> ViewId {
        self.child.id()
    }

    pub fn child_options(&self) -> ViewOptions {
        self.child.options()
    }

    pub fn focusable(&self) -> bool {
        self.child.options().is_focusable()
    }

    pub fn size(&self) -> Size {
        self.child.size()
    }

    pub fn child_contents(&self) -> &dyn Compositable {
        self.child.contents()
    }

    // ─── Mutation (crate-internal only) ─────────────────

    pub(crate) fn set_origin(&mut self, origin: Point) {
        self.origin = origin;
    }

    pub(crate) fn size_hint(&self) -> SizeHint {
        self.child.size_hint()
    }

    pub(crate) fn resize_child(&mut self, size: Size) {
        self.child.resize(size);
    }

    pub(crate) fn render_if_dirty(&mut self) {
        if self.child.dirty() {
            self.child.render();
        }
    }

    pub(crate) fn select_child(&mut self) {
        self.child.select();
    }

    pub(crate) fn unselect_child(&mut self) {
        self.child.unselect();
    }

    pub(crate) fn handle_event(&mut self, event: &Event) -> HandleResult {
        self.child.handle_event(event)
    }

    pub(crate) fn detach_child(&mut self) {
        self.child.detach();
    }

    pub(crate) fn take_child(self) -> Option<Box<dyn View>> {
        Some(self.child)
    }

    #[allow(dead_code)] // Used when re-parenting children
    pub(crate) fn attach_child(&mut self, parent: std::sync::Arc<dyn crate::event::ParentHandle>) {
        self.child.attach(parent);
    }
}
