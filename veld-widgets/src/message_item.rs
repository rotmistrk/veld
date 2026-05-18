//! MessageItem — flash message with timeout.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use crate::sat_u16;
use crate::status_item_content::{PendingEmit, StatusItemContent};

/// Command ID that delivers a message to this item.
pub const CM_STATUS_MESSAGE: u16 = 900;
/// Command ID to show toast (emitted when message is displaced).
pub const CM_SHOW_TOAST: u16 = 901;

/// Flash message display with auto-clear timeout.
pub struct MessageItem {
    text: String,
    timeout: u16,
    remaining: u16,
    pending: Option<PendingEmit>,
}

impl MessageItem {
    pub fn new(timeout_ticks: u16) -> Self {
        Self {
            text: String::new(),
            timeout: timeout_ticks,
            remaining: 0,
            pending: None,
        }
    }
}

impl LeafContent for MessageItem {
    fn draw(&mut self, buf: &mut dyn Drawable, _size: Size, _focused: bool) {
        if !self.text.is_empty() {
            buf.set_style(StyleId::DEFAULT);
            buf.print(Point::new(0, 0), &self.text);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Tick => {
                if self.remaining > 0 {
                    self.remaining -= 1;
                    if self.remaining == 0 {
                        // Expired — push to toast
                        if !self.text.is_empty() {
                            let msg = std::mem::take(&mut self.text);
                            self.pending = Some(PendingEmit::new(CM_SHOW_TOAST, Some(Box::new(msg))));
                        }
                    }
                }
                HandleResult::Ignored
            }
            Event::Command { id, data } if *id == CM_STATUS_MESSAGE => {
                // Displace current message to toast if non-empty
                if !self.text.is_empty() {
                    let old = std::mem::take(&mut self.text);
                    self.pending = Some(PendingEmit::new(CM_SHOW_TOAST, Some(Box::new(old))));
                }
                // Set new message
                if let Some(msg) = data.as_ref().and_then(|d| d.downcast_ref::<String>()) {
                    self.text = msg.clone();
                    self.remaining = self.timeout;
                }
                HandleResult::Consumed
            }
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        let w = sat_u16(self.text.len());
        SizeHint::new(
            Size::new(w, 1),
            Size::new(w, 1),
            Some(Size::new(w, 1)),
            Stretch::default(),
        )
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::new(false, false, false, false)
    }
}

impl StatusItemContent for MessageItem {
    fn take_pending(&mut self) -> Option<PendingEmit> {
        self.pending.take()
    }
}
