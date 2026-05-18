//! Event dispatch logic for GroupCore (three-phase + mouse).

use crate::event::{Event, HandleResult, KeyEvent, MouseEvent};
use crate::geometry::Point;
use crate::group::GroupCore;
use crate::group_chrome::{ChildSlot, GroupChrome};

impl<C: GroupChrome> GroupCore<C> {
    /// Three-phase event dispatch.
    pub(crate) fn dispatch(&mut self, event: &Event) -> HandleResult {
        // Phase 1: preprocess
        for slot in &mut self.slots {
            if slot.child_options().preprocess() && slot.handle_event(event) == HandleResult::Consumed {
                return HandleResult::Consumed;
            }
        }
        // Focus navigation (between phases 1 and 2)
        if let Event::Key(key) = event {
            if self.try_focus_navigate(key) {
                return HandleResult::Consumed;
            }
        }
        // Phase 2: focused/modal
        let target = self.modal_index().unwrap_or(self.focused_idx);
        if let Some(slot) = self.slots.get_mut(target) {
            if slot.handle_event(event) == HandleResult::Consumed {
                return HandleResult::Consumed;
            }
        }
        // Phase 3: postprocess
        for slot in &mut self.slots {
            if slot.child_options().postprocess() && slot.handle_event(event) == HandleResult::Consumed {
                return HandleResult::Consumed;
            }
        }
        HandleResult::Ignored
    }

    fn try_focus_navigate(&mut self, key: &KeyEvent) -> bool {
        if !self.focus_strategy.consumes_key(key) {
            return false;
        }
        if let Some(new_idx) = self.focus_strategy.navigate(key, self.focused_idx, &self.slots) {
            self.focus_child(new_idx);
            return true;
        }
        false
    }

    pub(crate) fn dispatch_mouse(&mut self, mouse: &MouseEvent) -> HandleResult {
        let hit = self
            .slots
            .iter_mut()
            .filter(|s| hit_test(s, mouse))
            .max_by_key(|s| s.z_order());

        if let Some(slot) = hit {
            let origin = slot.origin();
            let translated = Event::Mouse(MouseEvent::new(
                mouse.action(),
                mouse.button(),
                Point::new(
                    mouse.x().saturating_sub(origin.x()),
                    mouse.y().saturating_sub(origin.y()),
                ),
                Point::new(mouse.abs_x(), mouse.abs_y()),
                mouse.sub_x(),
                mouse.sub_y(),
                mouse.modifiers(),
            ));
            slot.handle_event(&translated)
        } else {
            HandleResult::Ignored
        }
    }

    fn modal_index(&self) -> Option<usize> {
        self.slots.iter().position(|s| s.child_options().modal())
    }
}

fn hit_test(slot: &ChildSlot, mouse: &MouseEvent) -> bool {
    let origin = slot.origin();
    let sz = slot.child_size();
    mouse.x() >= origin.x()
        && mouse.y() >= origin.y()
        && mouse.x() < origin.x() + sz.w()
        && mouse.y() < origin.y() + sz.h()
}
