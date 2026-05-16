//! GroupCore<C> — generic group view. Implements View once for all groups.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::buffer::Buffer;
use crate::compositable::Compositable;
use crate::drawable::Drawable;
use crate::event::{
    Event, EventCollector, GroupParentHandle, HandleResult, MouseEvent,
    ParentHandle, ViewId, ViewOptions,
};
use crate::geometry::{Point, Size};
use crate::layout::{Layout, SizeHint};
use crate::theme::Theme;
use crate::view::View;

/// Associated data for a child in a group.
pub struct ChildSlot {
    pub(crate) origin: Point,
    pub(crate) z_order: i16,
    pub(crate) child: Box<dyn View>,
}

/// User implements this for group chrome (non-geometric decoration).
pub trait GroupChrome: Send {
    /// Draw own decoration into buffer (borders drawn by group from layout).
    fn draw(
        &mut self,
        buf: &mut dyn Drawable,
        size: Size,
        slots: &[ChildSlot],
        focused_idx: usize,
    );

    /// Handle event (chrome-specific, e.g. tab switching keys).
    fn handle_event(&mut self, _event: &Event) -> HandleResult {
        HandleResult::Ignored
    }
}

/// Generic group view.
pub struct GroupCore<C: GroupChrome> {
    id: ViewId,
    chrome: C,
    layout: Box<dyn Layout>,
    buffer: Buffer,
    size: Size,
    self_dirty: bool,
    tree_dirty: Arc<AtomicBool>,
    focused: bool,
    slots: Vec<ChildSlot>,
    focused_idx: usize,
    parent: Option<Arc<dyn ParentHandle>>,
    collector: Arc<EventCollector>,
}

impl<C: GroupChrome> GroupCore<C> {
    pub fn new(chrome: C, layout: Box<dyn Layout>, theme: Arc<Theme>) -> Self {
        Self {
            id: ViewId::new(),
            chrome,
            layout,
            buffer: Buffer::new(0, 0, theme),
            size: Size::default(),
            self_dirty: true,
            tree_dirty: Arc::new(AtomicBool::new(false)),
            focused: false,
            slots: Vec::new(),
            focused_idx: 0,
            parent: None,
            collector: Arc::new(EventCollector::new()),
        }
    }

    pub fn add_child(&mut self, z_order: i16, mut child: Box<dyn View>) {
        let handle = self.make_child_handle();
        child.attach(handle);
        self.slots.push(ChildSlot {
            origin: Point::default(),
            z_order,
            child,
        });
        self.mark_self_dirty();
        self.do_layout();
    }

    pub fn remove_child(&mut self, id: ViewId) -> Option<Box<dyn View>> {
        let pos = self.slots.iter().position(|s| s.child.id() == id)?;
        let mut slot = self.slots.remove(pos);
        slot.child.detach();
        if self.focused_idx >= self.slots.len() && self.focused_idx > 0 {
            self.focused_idx -= 1;
        }
        self.mark_self_dirty();
        Some(slot.child)
    }

    pub fn child_count(&self) -> usize {
        self.slots.len()
    }

    pub fn chrome(&self) -> &C {
        &self.chrome
    }

    pub fn chrome_mut(&mut self) -> &mut C {
        &mut self.chrome
    }

    pub fn set_layout(&mut self, layout: Box<dyn Layout>) {
        self.layout = layout;
        self.mark_self_dirty();
        self.do_layout();
    }

    /// Three-phase event dispatch.
    fn dispatch(&mut self, event: &Event) -> HandleResult {
        // Phase 1: preprocess
        for slot in &mut self.slots {
            if slot.child.options().preprocess
                && slot.child.handle_event(event) == HandleResult::Consumed
            {
                return HandleResult::Consumed;
            }
        }
        // Phase 2: focused/modal
        let target = self.modal_index().unwrap_or(self.focused_idx);
        if let Some(slot) = self.slots.get_mut(target) {
            if slot.child.handle_event(event) == HandleResult::Consumed {
                return HandleResult::Consumed;
            }
        }
        // Phase 3: postprocess
        for slot in &mut self.slots {
            if slot.child.options().postprocess
                && slot.child.handle_event(event) == HandleResult::Consumed
            {
                return HandleResult::Consumed;
            }
        }
        HandleResult::Ignored
    }

    fn dispatch_mouse(&mut self, mouse: &MouseEvent) -> HandleResult {
        let hit = self.slots.iter_mut()
            .filter(|s| {
                let sz = s.child.size();
                mouse.x >= s.origin.x
                    && mouse.y >= s.origin.y
                    && mouse.x < s.origin.x + sz.w
                    && mouse.y < s.origin.y + sz.h
            })
            .max_by_key(|s| s.z_order);

        if let Some(slot) = hit {
            let translated = Event::Mouse(MouseEvent {
                x: mouse.x.saturating_sub(slot.origin.x),
                y: mouse.y.saturating_sub(slot.origin.y),
                abs_x: mouse.abs_x,
                abs_y: mouse.abs_y,
                sub_x: mouse.sub_x,
                sub_y: mouse.sub_y,
                action: mouse.action,
                button: mouse.button,
                modifiers: mouse.modifiers,
            });
            slot.child.handle_event(&translated)
        } else {
            HandleResult::Ignored
        }
    }

    fn modal_index(&self) -> Option<usize> {
        self.slots.iter().position(|s| s.child.options().modal)
    }

    fn mark_self_dirty(&mut self) {
        self.self_dirty = true;
        self.tree_dirty.store(true, Ordering::Relaxed);
        if let Some(p) = &self.parent {
            p.mark_dirty();
        }
    }

    fn do_layout(&mut self) {
        let hints: Vec<SizeHint> = self.slots.iter()
            .map(|s| s.child.size_hint())
            .collect();
        let result = self.layout.compute(self.size, &hints);
        for (slot, geom) in self.slots.iter_mut().zip(result.slots.iter()) {
            slot.origin = geom.origin;
            let child_size = geom.size;
            if slot.child.size() != child_size {
                slot.child.resize(child_size);
            }
        }
        // Line segments stored for render — TODO: store in self
    }

    fn make_child_handle(&self) -> Arc<dyn ParentHandle> {
        Arc::new(GroupParentHandle {
            collector: self.collector.clone(),
            tree_dirty: self.tree_dirty.clone(),
            parent: self.parent.clone(),
        })
    }

    fn recomposite(&mut self) {
        self.buffer.fill_rect(
            0, 0, self.size.w, self.size.h, ' ',
        );

        let mut indices: Vec<usize> = (0..self.slots.len()).collect();
        indices.sort_by_key(|&i| self.slots[i].z_order);

        for &i in &indices {
            let slot = &self.slots[i];
            let contents = slot.child.contents();
            self.buffer.blit(contents, slot.origin);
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
            &mut self.buffer,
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
            if slot.child.dirty() {
                slot.child.render();
            }
        }

        self.recomposite();
    }

    fn contents(&self) -> &dyn Compositable {
        &self.buffer
    }

    fn dirty(&self) -> bool {
        self.self_dirty || self.tree_dirty.load(Ordering::Relaxed)
    }

    fn size(&self) -> Size {
        self.size
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::default() // TODO: compute from layout + children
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
            slot.child.select();
        }
        self.mark_self_dirty();
    }

    fn unselect(&mut self) {
        self.focused = false;
        if let Some(slot) = self.slots.get_mut(self.focused_idx) {
            slot.child.unselect();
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
