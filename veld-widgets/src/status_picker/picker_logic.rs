//! StatusItemContent implementation for StatusPicker.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use crate::sat_u16;
use crate::status_item_content::{PendingEmit, StatusItemContent};

use super::StatusPicker;

impl StatusPicker {
    pub(crate) fn select_current(&mut self) {
        let indices = self.filtered_indices();
        let Some(&idx) = indices.get(self.cursor) else {
            return;
        };
        if self.entries[idx].has_children() {
            self.descend(idx);
            return;
        }
        let cmd = self.entries[idx].command();
        let data = self.entries[idx].take_data();
        self.deactivate();
        self.pending = Some(PendingEmit::new(cmd, data));
    }

    pub(crate) fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        let code = key.code();
        if code == self.nav.cancel() {
            self.deactivate();
            return HandleResult::Consumed;
        }
        if code == self.nav.confirm() {
            self.select_current();
            return HandleResult::Consumed;
        }
        if self.handle_nav(code) {
            return HandleResult::Consumed;
        }
        if code == self.nav.up() {
            return self.handle_up();
        }
        self.handle_char_input(key)
    }

    fn handle_nav(&mut self, code: KeyCode) -> bool {
        if code == self.nav.next() || code == KeyCode::Tab {
            let count = self.filtered_indices().len();
            if count > 0 {
                self.cursor = (self.cursor + 1) % count;
            }
            return true;
        }
        if code == self.nav.prev() || code == KeyCode::BackTab {
            let count = self.filtered_indices().len();
            if count > 0 {
                self.cursor = self.cursor.checked_sub(1).unwrap_or(count - 1);
            }
            return true;
        }
        false
    }

    fn handle_up(&mut self) -> HandleResult {
        if !self.filter.is_empty() {
            self.filter.pop();
            self.cursor = 0;
        } else if !self.ascend() {
            self.deactivate();
        }
        HandleResult::Consumed
    }

    fn handle_char_input(&mut self, key: &KeyEvent) -> HandleResult {
        if let KeyCode::Char(ch) = key.code() {
            if !key.modifiers().ctrl() && !key.modifiers().alt() {
                if self.try_hotkey(ch) {
                    return HandleResult::Consumed;
                }
                self.filter.push(ch);
                self.cursor = 0;
                return HandleResult::Consumed;
            }
        }
        HandleResult::Consumed
    }

    fn try_hotkey(&mut self, ch: char) -> bool {
        let indices = self.filtered_indices();
        for &idx in &indices {
            if self.entries[idx].key() == Some(ch) {
                if self.entries[idx].has_children() {
                    self.descend(idx);
                    return true;
                }
                let cmd = self.entries[idx].command();
                let data = self.entries[idx].take_data();
                self.deactivate();
                self.pending = Some(PendingEmit::new(cmd, data));
                return true;
            }
        }
        false
    }

    fn draw_exclusive(&mut self, buf: &mut dyn Drawable, width: u16) {
        let indices = self.filtered_indices();
        let mut x = 0u16;
        if !self.filter.is_empty() {
            buf.set_style(StyleId::DEFAULT);
            buf.print(Point::new(0, 0), &self.filter);
            x += sat_u16(self.filter.len()) + 1;
        }
        for (vi, &idx) in indices.iter().enumerate() {
            if x >= width {
                break;
            }
            let entry = &self.entries[idx];
            let style = if vi == self.cursor {
                StyleId::SELECTION
            } else {
                StyleId::DEFAULT
            };
            buf.set_style(style);
            let text = format_entry_label(entry);
            buf.print(Point::new(x, 0), &text);
            x += sat_u16(text.len()) + 1;
        }
    }
}

impl LeafContent for StatusPicker {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        if self.active {
            self.draw_exclusive(buf, size.w());
        } else if !self.label_text.is_empty() {
            buf.set_style(StyleId::DEFAULT);
            buf.print(Point::new(0, 0), &self.label_text);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        let Event::Key(key) = event else {
            return HandleResult::Ignored;
        };
        if self.active {
            return self.handle_key(key);
        }
        if self.activate_keys.iter().any(|k| k == key) {
            self.activate();
            return HandleResult::Consumed;
        }
        HandleResult::Ignored
    }

    fn size_hint(&self) -> SizeHint {
        let w = if self.active {
            u16::MAX
        } else {
            sat_u16(self.label_text.len())
        };
        SizeHint::new(
            Size::new(w, 1),
            Size::new(w, 1),
            Some(Size::new(w, 1)),
            Stretch::default(),
        )
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::new(false, true, false, self.active)
    }
}

impl StatusItemContent for StatusPicker {
    fn take_pending(&mut self) -> Option<PendingEmit> {
        self.pending.take()
    }
}

fn format_entry_label(entry: &crate::picker_entry::PickerEntry) -> String {
    match entry.key() {
        Some(k) if entry.has_children() => format!("[{}:{}→]", k, entry.label()),
        Some(k) => format!("[{}:{}]", k, entry.label()),
        None if entry.has_children() => format!("[{}→]", entry.label()),
        None => format!("[{}]", entry.label()),
    }
}
