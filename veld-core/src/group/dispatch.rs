//! Event dispatch logic for GroupCore (three-phase + mouse).

use crate::event::{Event, HandleResult, MouseEvent};
use crate::group::GroupCore;
use crate::group_chrome::{ChildSlot, GroupChrome};

impl<C: GroupChrome> GroupCore<C> {
    /// Three-phase event dispatch.
    pub(crate) fn dispatch(&mut self, event: &Event) -> HandleResult {
        // Phase 1: preprocess
        for slot in &mut self.slots {
            if slot.child.options().preprocess && slot.child.handle_event(event) == HandleResult::Consumed {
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
            if slot.child.options().postprocess && slot.child.handle_event(event) == HandleResult::Consumed {
                return HandleResult::Consumed;
            }
        }
        HandleResult::Ignored
    }

    pub(crate) fn dispatch_mouse(&mut self, mouse: &MouseEvent) -> HandleResult {
        let hit = self
            .slots
            .iter_mut()
            .filter(|s| hit_test(s, mouse))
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

    pub(crate) fn modal_index(&self) -> Option<usize> {
        self.slots.iter().position(|s| s.child.options().modal)
    }
}

fn hit_test(slot: &ChildSlot, mouse: &MouseEvent) -> bool {
    let sz = slot.child.size();
    mouse.x >= slot.origin.x
        && mouse.y >= slot.origin.y
        && mouse.x < slot.origin.x + sz.w
        && mouse.y < slot.origin.y + sz.h
}
