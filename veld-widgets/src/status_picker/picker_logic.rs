//! StatusItem implementation for StatusPicker.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, KeyCode, KeyEvent};
use veld_core::geometry::Point;
use veld_core::style::StyleId;

use crate::gravity::Gravity;
use crate::status_action::StatusAction;
use crate::status_item::StatusItem;

use super::StatusPicker;

impl StatusPicker {
    pub(crate) fn select_current(&mut self) -> StatusAction {
        let indices = self.filtered_indices();
        let Some(&idx) = indices.get(self.cursor) else {
            return StatusAction::Consumed;
        };
        if self.entries[idx].has_children() {
            self.descend(idx);
            return StatusAction::Consumed;
        }
        let cmd = self.entries[idx].command();
        let data = self.entries[idx].take_data();
        self.deactivate();
        StatusAction::Emit(cmd, data)
    }

    pub(crate) fn handle_key(&mut self, key: &KeyEvent) -> StatusAction {
        let code = key.code();
        if code == self.nav.cancel() {
            self.deactivate();
            return StatusAction::Deactivate;
        }
        if code == self.nav.confirm() {
            return self.select_current();
        }
        if self.handle_nav(code) {
            return StatusAction::Consumed;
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

    fn handle_up(&mut self) -> StatusAction {
        if !self.filter.is_empty() {
            self.filter.pop();
            self.cursor = 0;
        } else if !self.ascend() {
            self.deactivate();
            return StatusAction::Deactivate;
        }
        StatusAction::Consumed
    }

    fn handle_char_input(&mut self, key: &KeyEvent) -> StatusAction {
        if let KeyCode::Char(ch) = key.code() {
            if !key.modifiers().ctrl() && !key.modifiers().alt() {
                if let Some(action) = self.try_hotkey(ch) {
                    return action;
                }
                self.filter.push(ch);
                self.cursor = 0;
                return StatusAction::Consumed;
            }
        }
        StatusAction::Consumed
    }

    fn try_hotkey(&mut self, ch: char) -> Option<StatusAction> {
        let indices = self.filtered_indices();
        for &idx in &indices {
            if self.entries[idx].key() == Some(ch) {
                if self.entries[idx].has_children() {
                    self.descend(idx);
                    return Some(StatusAction::Consumed);
                }
                let cmd = self.entries[idx].command();
                let data = self.entries[idx].take_data();
                self.deactivate();
                return Some(StatusAction::Emit(cmd, data));
            }
        }
        None
    }
}

impl StatusItem for StatusPicker {
    fn label(&self) -> &str {
        &self.label_text
    }
    fn gravity(&self) -> Gravity {
        self.gravity
    }
    fn is_exclusive(&self) -> bool {
        self.active
    }

    fn handle_event(&mut self, event: &Event) -> StatusAction {
        let Event::Key(key) = event else {
            return StatusAction::Ignored;
        };
        if self.active {
            return self.handle_key(key);
        }
        if self.activate_keys.iter().any(|k| k == key) {
            self.activate();
            return StatusAction::Activate;
        }
        StatusAction::Ignored
    }

    fn draw_exclusive(&mut self, buf: &mut dyn Drawable, width: u16) {
        let indices = self.filtered_indices();
        let mut x = 0u16;
        if !self.filter.is_empty() {
            buf.set_style(StyleId::DEFAULT);
            buf.print(Point::new(0, 0), &self.filter);
            x += crate::sat_u16(self.filter.len()) + 1;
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
            x += crate::sat_u16(text.len()) + 1;
        }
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
