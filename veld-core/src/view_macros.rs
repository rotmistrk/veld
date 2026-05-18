//! View delegation macros (migration compat from TXV).

/// Delegates View trait boilerplate to a `ViewState` field.
#[macro_export]
macro_rules! delegate_view_state {
    ($field:ident) => {
        $crate::delegate_view_state!($field, override {});
    };
    ($field:ident, override { $($skip:ident),* $(,)? }) => {
        $crate::__dvs_maybe!(id, [$($skip),*], {
            fn id(&self) -> $crate::event::ViewId { self.$field.id() }
        });
        $crate::__dvs_maybe!(render, [$($skip),*], {
            fn render(&mut self) { self.draw(); self.$field.mark_redrawn(); }
        });
        $crate::__dvs_maybe!(contents, [$($skip),*], {
            fn contents(&self) -> &dyn $crate::compositable::Compositable {
                self.$field.buffer()
            }
        });
        $crate::__dvs_maybe!(dirty, [$($skip),*], {
            fn dirty(&self) -> bool { self.$field.is_dirty() }
        });
        $crate::__dvs_maybe!(size, [$($skip),*], {
            fn size(&self) -> $crate::geometry::Size { self.$field.size() }
        });
        $crate::__dvs_maybe!(resize, [$($skip),*], {
            fn resize(&mut self, size: $crate::geometry::Size) { self.$field.resize(size); }
        });
        $crate::__dvs_maybe!(options, [$($skip),*], {
            fn options(&self) -> $crate::event::ViewOptions { self.$field.options() }
        });
        $crate::__dvs_maybe!(attach, [$($skip),*], {
            fn attach(&mut self, parent: std::sync::Arc<dyn $crate::event::ParentHandle>) {
                self.$field.attach(parent);
            }
        });
        $crate::__dvs_maybe!(detach, [$($skip),*], {
            fn detach(&mut self) { self.$field.detach(); }
        });
        $crate::__dvs_maybe!(title, [$($skip),*], {
            fn title(&self) -> &str { self.$field.title() }
        });
        $crate::__dvs_maybe!(select, [$($skip),*], {
            fn select(&mut self) {
                self.$field.set_focused(true);
                self.$field.mark_dirty();
            }
        });
        $crate::__dvs_maybe!(unselect, [$($skip),*], {
            fn unselect(&mut self) {
                self.$field.set_focused(false);
                self.$field.mark_dirty();
            }
        });
        $crate::__dvs_maybe!(needs_redraw, [$($skip),*], {
            fn needs_redraw(&self) -> bool { self.$field.is_dirty() }
        });
        $crate::__dvs_maybe!(draw, [$($skip),*], {
            fn draw(&mut self) {}
        });
    };
}

/// Delegates View trait methods to an inner dyn View field.
#[macro_export]
macro_rules! delegate_view {
    ($field:ident, override { $($skip:ident),* $(,)? }) => {
        $crate::__dvs_maybe!(id, [$($skip),*], {
            fn id(&self) -> $crate::event::ViewId { self.$field.id() }
        });
        $crate::__dvs_maybe!(render, [$($skip),*], {
            fn render(&mut self) { self.$field.render(); }
        });
        $crate::__dvs_maybe!(contents, [$($skip),*], {
            fn contents(&self) -> &dyn $crate::compositable::Compositable {
                self.$field.contents()
            }
        });
        $crate::__dvs_maybe!(dirty, [$($skip),*], {
            fn dirty(&self) -> bool { self.$field.dirty() }
        });
        $crate::__dvs_maybe!(size, [$($skip),*], {
            fn size(&self) -> $crate::geometry::Size { self.$field.size() }
        });
        $crate::__dvs_maybe!(resize, [$($skip),*], {
            fn resize(&mut self, size: $crate::geometry::Size) { self.$field.resize(size); }
        });
        $crate::__dvs_maybe!(handle_event, [$($skip),*], {
            fn handle_event(
                &mut self,
                event: &$crate::event::Event,
            ) -> $crate::event::HandleResult {
                self.$field.handle_event(event)
            }
        });
        $crate::__dvs_maybe!(options, [$($skip),*], {
            fn options(&self) -> $crate::event::ViewOptions { self.$field.options() }
        });
        $crate::__dvs_maybe!(attach, [$($skip),*], {
            fn attach(&mut self, parent: std::sync::Arc<dyn $crate::event::ParentHandle>) {
                self.$field.attach(parent);
            }
        });
        $crate::__dvs_maybe!(detach, [$($skip),*], {
            fn detach(&mut self) { self.$field.detach(); }
        });
        $crate::__dvs_maybe!(title, [$($skip),*], {
            fn title(&self) -> &str { self.$field.title() }
        });
        $crate::__dvs_maybe!(select, [$($skip),*], {
            fn select(&mut self) { self.$field.select(); }
        });
        $crate::__dvs_maybe!(unselect, [$($skip),*], {
            fn unselect(&mut self) { self.$field.unselect(); }
        });
        $crate::__dvs_maybe!(draw, [$($skip),*], {
            fn draw(&mut self) { self.$field.draw(); }
        });
        $crate::__dvs_maybe!(can_close, [$($skip),*], {
            fn can_close(&self) -> $crate::close_result::CloseResult {
                self.$field.can_close()
            }
        });
    };
}

/// Skip-list helper: emit body only if method name is NOT in the skip list.
#[doc(hidden)]
#[macro_export]
macro_rules! __dvs_maybe {
    // Method is first in skip list → skip
    (id, [id $(, $rest:ident)*], { $($body:tt)* }) => {};
    (render, [render $(, $rest:ident)*], { $($body:tt)* }) => {};
    (contents, [contents $(, $rest:ident)*], { $($body:tt)* }) => {};
    (dirty, [dirty $(, $rest:ident)*], { $($body:tt)* }) => {};
    (size, [size $(, $rest:ident)*], { $($body:tt)* }) => {};
    (resize, [resize $(, $rest:ident)*], { $($body:tt)* }) => {};
    (options, [options $(, $rest:ident)*], { $($body:tt)* }) => {};
    (attach, [attach $(, $rest:ident)*], { $($body:tt)* }) => {};
    (detach, [detach $(, $rest:ident)*], { $($body:tt)* }) => {};
    (title, [title $(, $rest:ident)*], { $($body:tt)* }) => {};
    (select, [select $(, $rest:ident)*], { $($body:tt)* }) => {};
    (unselect, [unselect $(, $rest:ident)*], { $($body:tt)* }) => {};
    (needs_redraw, [needs_redraw $(, $rest:ident)*], { $($body:tt)* }) => {};
    (draw, [draw $(, $rest:ident)*], { $($body:tt)* }) => {};
    (handle_event, [handle_event $(, $rest:ident)*], { $($body:tt)* }) => {};
    (handle_event, [handle $(, $rest:ident)*], { $($body:tt)* }) => {};
    (can_close, [can_close $(, $rest:ident)*], { $($body:tt)* }) => {};
    // Method not first → recurse with tail
    ($method:ident, [$head:ident $(, $rest:ident)*], { $($body:tt)* }) => {
        $crate::__dvs_maybe!($method, [$($rest),*], { $($body)* });
    };
    // Empty skip list → emit
    ($method:ident, [], { $($body:tt)* }) => { $($body)* };
}

/// Delegates View trait methods to a GroupState field.
#[macro_export]
macro_rules! delegate_group_state {
    ($field:ident, override { $($skip:ident),* $(,)? }) => {
        $crate::__dvs_maybe!(id, [$($skip),*], {
            fn id(&self) -> $crate::event::ViewId { self.$field.view.id() }
        });
        $crate::__dvs_maybe!(render, [$($skip),*], {
            fn render(&mut self) {
                self.draw();
                self.$field.view.mark_redrawn();
            }
        });
        $crate::__dvs_maybe!(contents, [$($skip),*], {
            fn contents(&self) -> &dyn $crate::compositable::Compositable {
                self.$field.view.buffer()
            }
        });
        $crate::__dvs_maybe!(dirty, [$($skip),*], {
            fn dirty(&self) -> bool { self.$field.any_dirty() }
        });
        $crate::__dvs_maybe!(size, [$($skip),*], {
            fn size(&self) -> $crate::geometry::Size { self.$field.view.size() }
        });
        $crate::__dvs_maybe!(resize, [$($skip),*], {
            fn resize(&mut self, size: $crate::geometry::Size) { self.$field.view.resize(size); }
        });
        $crate::__dvs_maybe!(options, [$($skip),*], {
            fn options(&self) -> $crate::event::ViewOptions { self.$field.view.options() }
        });
        $crate::__dvs_maybe!(attach, [$($skip),*], {
            fn attach(&mut self, parent: std::sync::Arc<dyn $crate::event::ParentHandle>) {
                self.$field.view.attach(parent);
            }
        });
        $crate::__dvs_maybe!(detach, [$($skip),*], {
            fn detach(&mut self) { self.$field.view.detach(); }
        });
        $crate::__dvs_maybe!(title, [$($skip),*], {
            fn title(&self) -> &str { self.$field.view.title() }
        });
        $crate::__dvs_maybe!(select, [$($skip),*], {
            fn select(&mut self) {
                self.$field.view.set_focused(true);
                self.$field.view.mark_dirty();
                self.$field.select_focused();
            }
        });
        $crate::__dvs_maybe!(unselect, [$($skip),*], {
            fn unselect(&mut self) {
                self.$field.view.set_focused(false);
                self.$field.view.mark_dirty();
                self.$field.unselect_focused();
            }
        });
        $crate::__dvs_maybe!(draw, [$($skip),*], {
            fn draw(&mut self) {}
        });
        $crate::__dvs_maybe!(handle_event, [$($skip),*], {
            fn handle_event(
                &mut self,
                event: &$crate::event::Event,
            ) -> $crate::event::HandleResult {
                $crate::event::HandleResult::Ignored
            }
        });
    };
}
