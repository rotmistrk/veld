//! GroupCore<C> — generic group view. Implements View once for all groups.

mod dispatch;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::buffer::Buffer;
use crate::compositable::Compositable;
use crate::drawable::{Drawable, ViewBuffer};
use crate::event::{Event, EventCollector, GroupParentHandle, HandleResult, ParentHandle, ViewId, ViewOptions};
use crate::focus::{FocusStrategy, LinearFocus};
use crate::geometry::{Point, Size};
use crate::group_chrome::{ChildSlot, GroupChrome};
use crate::layout::{Layout, LineSegment, Orientation, SizeHint};
use crate::theme::Theme;
use crate::view::View;

/// Generic group view.
pub struct GroupCore<C: GroupChrome> {
    id: ViewId,
    chrome: C,
    layout: Box<dyn Layout>,
    focus_strategy: Box<dyn FocusStrategy>,
    buffer: Box<dyn ViewBuffer>,
    size: Size,
    self_dirty: bool,
    tree_dirty: Arc<AtomicBool>,
    focused: bool,
    slots: Vec<ChildSlot>,
    focused_idx: usize,
    line_segments: Vec<LineSegment>,
    parent: Option<Arc<dyn ParentHandle>>,
    collector: Arc<EventCollector>,
}

impl<C: GroupChrome> GroupCore<C> {
    pub fn new(chrome: C, layout: Box<dyn Layout>, theme: Arc<dyn Theme>) -> Self {
        Self {
            id: ViewId::new(),
            chrome,
            layout,
            focus_strategy: Box::new(LinearFocus::new()),
            buffer: Box::new(Buffer::new(0, 0, theme)),
            size: Size::default(),
            self_dirty: true,
            tree_dirty: Arc::new(AtomicBool::new(false)),
            focused: false,
            slots: Vec::new(),
            focused_idx: 0,
            line_segments: Vec::new(),
            parent: None,
            collector: Arc::new(EventCollector::new()),
        }
    }

    pub fn add_child(&mut self, z_order: i16, mut child: Box<dyn View>) {
        let handle = self.make_child_handle();
        child.attach(handle);
        self.slots.push(ChildSlot::new(Point::default(), z_order, child));
        self.mark_self_dirty();
        self.do_layout();
    }

    pub fn remove_child(&mut self, id: ViewId) -> Option<Box<dyn View>> {
        let pos = self.slots.iter().position(|s| s.child_id() == id)?;
        let mut slot = self.slots.remove(pos);
        slot.detach_child();
        if self.focused_idx >= self.slots.len() && self.focused_idx > 0 {
            self.focused_idx -= 1;
        }
        self.mark_self_dirty();
        slot.take_child()
    }

    pub fn child_count(&self) -> usize {
        self.slots.len()
    }

    pub fn focus_child(&mut self, index: usize) {
        if index >= self.slots.len() {
            return;
        }
        if index != self.focused_idx {
            if self.focused {
                self.slots[self.focused_idx].unselect_child();
            }
            self.focused_idx = index;
            if self.focused {
                self.slots[self.focused_idx].select_child();
            }
        }
    }

    pub fn chrome(&self) -> &C {
        &self.chrome
    }

    pub fn focused_idx(&self) -> usize {
        self.focused_idx
    }

    pub fn chrome_mut(&mut self) -> &mut C {
        &mut self.chrome
    }

    pub fn set_layout(&mut self, layout: Box<dyn Layout>) {
        self.layout = layout;
        self.mark_self_dirty();
        self.do_layout();
    }

    pub fn set_focus_strategy(&mut self, strategy: Box<dyn FocusStrategy>) {
        self.focus_strategy = strategy;
    }

    fn mark_self_dirty(&mut self) {
        self.self_dirty = true;
        self.tree_dirty.store(true, Ordering::Relaxed);
        if let Some(p) = &self.parent {
            p.mark_dirty();
        }
    }

    fn do_layout(&mut self) {
        let hints: Vec<SizeHint> = self.slots.iter().map(|s| s.size_hint()).collect();
        let result = self.layout.compute(self.size, &hints);
        for (slot, geom) in self.slots.iter_mut().zip(result.slots().iter()) {
            slot.set_origin(geom.origin());
            if slot.child_size() != geom.size() {
                slot.resize_child(geom.size());
            }
        }
        self.line_segments = result.lines().to_vec();
    }

    fn make_child_handle(&self) -> Arc<dyn ParentHandle> {
        Arc::new(GroupParentHandle::new(
            self.collector.clone(),
            self.tree_dirty.clone(),
            self.parent.clone(),
        ))
    }

    fn recomposite(&mut self) {
        self.buffer.fill_rect(0, 0, self.size.w(), self.size.h(), ' ');
        let mut indices: Vec<usize> = (0..self.slots.len()).collect();
        indices.sort_by_key(|&i| self.slots[i].z_order());
        for &i in &indices {
            let slot = &self.slots[i];
            self.buffer.blit(slot.child_contents(), slot.origin());
        }
    }

    fn draw_line_segments(&mut self) {
        let buf = self.buffer.as_mut() as &mut dyn Drawable;
        for seg in &self.line_segments {
            buf.set_style(seg.style_id());
            match seg.orientation() {
                Orientation::Horizontal => {
                    buf.hline(seg.pos(), seg.start(), seg.end(), seg.glyph_id());
                }
                Orientation::Vertical => {
                    buf.vline(seg.pos(), seg.start(), seg.end(), seg.glyph_id());
                }
            }
        }
    }
}

// ─── View impl ──────────────────────────────────────────

impl<C: GroupChrome + Send> View for GroupCore<C> {
    fn id(&self) -> ViewId {
        self.id
    }

    fn draw(&mut self) {
        self.chrome.draw(
            self.buffer.as_mut() as &mut dyn Drawable,
            self.size,
            &self.slots,
            self.focused_idx,
        );
    }

    fn render(&mut self) {
        let tree = self.tree_dirty.swap(false, Ordering::Relaxed);
        if !self.self_dirty && !tree {
            return;
        }
        if self.self_dirty {
            self.draw();
            self.self_dirty = false;
        }
        for slot in &mut self.slots {
            slot.render_if_dirty();
        }
        self.recomposite();
        self.draw_line_segments();
    }

    fn contents(&self) -> &dyn Compositable {
        self.buffer.as_ref() as &dyn Compositable
    }

    fn dirty(&self) -> bool {
        self.self_dirty || self.tree_dirty.load(Ordering::Relaxed)
    }

    fn size(&self) -> Size {
        self.size
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::default()
    }

    fn resize(&mut self, size: Size) {
        if self.size != size {
            self.size = size;
            self.buffer.resize(size);
            self.mark_self_dirty();
            self.do_layout();
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        if self.chrome.handle_event(event) == HandleResult::Consumed {
            return HandleResult::Consumed;
        }
        if let Event::Mouse(mouse) = event {
            return self.dispatch_mouse(mouse);
        }
        self.dispatch(event)
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }

    fn select(&mut self) {
        self.focused = true;
        if let Some(slot) = self.slots.get_mut(self.focused_idx) {
            slot.select_child();
        }
        self.mark_self_dirty();
    }

    fn unselect(&mut self) {
        self.focused = false;
        if let Some(slot) = self.slots.get_mut(self.focused_idx) {
            slot.unselect_child();
        }
        self.mark_self_dirty();
    }

    fn attach(&mut self, parent: Arc<dyn ParentHandle>) {
        self.parent = Some(parent);
    }

    fn detach(&mut self) {
        self.parent = None;
    }
}
