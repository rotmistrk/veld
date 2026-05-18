//! TabPanelChrome — GroupChrome for tabbed panels.
//!
//! Draws the tab bar in row 0 and shows only the active child below.
//! Coordinates with an internal TabBar for label/order management.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode};
use veld_core::geometry::{Point, Size};
use veld_core::group_chrome::{ChildSlot, GroupChrome};
use veld_core::style::StyleId;

use crate::tab_bar::TabBar;

/// GroupChrome that renders a tab bar on row 0 and shows one child at a time.
pub struct TabPanelChrome {
    tab_bar: TabBar,
    active: usize,
}

impl TabPanelChrome {
    pub fn new() -> Self {
        Self {
            tab_bar: TabBar::new(),
            active: 0,
        }
    }

    pub fn active(&self) -> usize {
        self.active
    }

    pub fn set_active(&mut self, index: usize) {
        self.active = index;
        self.tab_bar.set_active(index);
    }

    pub fn tab_bar(&self) -> &TabBar {
        &self.tab_bar
    }

    pub fn tab_bar_mut(&mut self) -> &mut TabBar {
        &mut self.tab_bar
    }
}

impl Default for TabPanelChrome {
    fn default() -> Self {
        Self::new()
    }
}

impl GroupChrome for TabPanelChrome {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, slots: &[ChildSlot], _focused_idx: usize) {
        if size.h() == 0 || size.w() == 0 {
            return;
        }
        // Draw tab bar in row 0
        buf.set_style(StyleId::DEFAULT);
        self.draw_tabs(buf, size.w(), slots);
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        if let Event::Key(key) = event {
            let m = key.modifiers();
            if key.code() == KeyCode::Tab && m.ctrl() && !m.shift() {
                self.tab_bar.next_tab();
                self.active = self.tab_bar.active();
                return HandleResult::Consumed;
            }
            if key.code() == KeyCode::Tab && m.ctrl() && m.shift() {
                self.tab_bar.prev_tab();
                self.active = self.tab_bar.active();
                return HandleResult::Consumed;
            }
            if m.alt() && !m.ctrl() {
                if let KeyCode::Char(c) = key.code() {
                    if let Some(n) = c.to_digit(10) {
                        if n >= 1 {
                            self.tab_bar.activate_by_index(n as usize);
                            self.active = self.tab_bar.active();
                            return HandleResult::Consumed;
                        }
                    }
                }
            }
        }
        HandleResult::Ignored
    }
}

impl TabPanelChrome {
    fn draw_tabs(&self, buf: &mut dyn Drawable, width: u16, slots: &[ChildSlot]) {
        let mut x: u16 = 0;
        for (i, _slot) in slots.iter().enumerate() {
            let label = self.tab_bar.tab_label(i);
            if label.is_empty() {
                continue;
            }
            let dirty = if self.tab_bar.is_dirty(i) {
                "•"
            } else {
                ""
            };
            let text = format!(" {}{} ", label, dirty);
            let len = crate::sat_u16(text.chars().count());
            if x + len > width {
                break;
            }
            if i == self.active {
                buf.set_style(StyleId::SELECTION);
            } else {
                buf.set_style(StyleId::DEFAULT);
            }
            buf.print(Point::new(x, 0), &text);
            x += len;
        }
    }
}
