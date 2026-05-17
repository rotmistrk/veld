//! TabBar — a LeafContent that renders tab labels with collapsible overflow.
use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

struct Tab {
    label: String,
    closeable: bool,
}

/// Tab bar widget — renders tab labels in a single row with overflow.
pub struct TabBar {
    tabs: Vec<Tab>,
    active: usize,
    width: u16,
    closeable: bool,
}

impl Default for TabBar {
    fn default() -> Self {
        Self::new()
    }
}

impl TabBar {
    pub fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active: 0,
            width: 80,
            closeable: false,
        }
    }

    pub fn with_closeable(mut self, closeable: bool) -> Self {
        self.closeable = closeable;
        self
    }

    pub fn add_tab(&mut self, label: &str) -> usize {
        let idx = self.tabs.len();
        self.tabs.push(Tab {
            label: label.to_string(),
            closeable: self.closeable,
        });
        idx
    }

    pub fn add_tab_closeable(&mut self, label: &str, closeable: bool) -> usize {
        let idx = self.tabs.len();
        self.tabs.push(Tab {
            label: label.to_string(),
            closeable,
        });
        idx
    }

    pub fn remove_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.tabs.remove(index);
            self.clamp_active();
        }
    }

    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    pub fn active(&self) -> usize {
        self.active
    }

    pub fn set_active(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active = index;
        }
    }

    pub fn tab_label(&self, index: usize) -> &str {
        &self.tabs[index].label
    }

    pub fn set_tab_label(&mut self, index: usize, label: &str) {
        if index < self.tabs.len() {
            self.tabs[index].label = label.to_string();
        }
    }

    pub fn set_width(&mut self, w: u16) {
        self.width = w;
    }

    pub fn next_tab(&mut self) {
        if !self.tabs.is_empty() {
            self.active = (self.active + 1) % self.tabs.len();
        }
    }

    pub fn prev_tab(&mut self) {
        if !self.tabs.is_empty() {
            self.active = (self.active + self.tabs.len() - 1) % self.tabs.len();
        }
    }

    pub fn close_active(&mut self) -> Option<String> {
        if self.tabs.is_empty() || !self.tabs[self.active].closeable {
            return None;
        }
        let label = self.tabs.remove(self.active).label;
        self.clamp_active();
        Some(label)
    }

    fn clamp_active(&mut self) {
        if self.tabs.is_empty() {
            self.active = 0;
        } else if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        }
    }

    fn tab_cell_width(&self, i: usize) -> u16 {
        1 + self.tabs[i].label.len() as u16 + u16::from(self.tabs[i].closeable) * 2
    }

    fn total_width(&self) -> u16 {
        if self.tabs.is_empty() {
            return 1;
        }
        (0..self.tabs.len()).map(|i| self.tab_cell_width(i)).sum::<u16>() + 1
    }

    fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        let m = key.modifiers();
        let is_next = key.code() == KeyCode::Right || (key.code() == KeyCode::Tab && m.ctrl() && !m.shift());
        let is_prev = key.code() == KeyCode::Left || (key.code() == KeyCode::Tab && m.ctrl() && m.shift());
        if is_next {
            self.next_tab();
            HandleResult::Consumed
        } else if is_prev {
            self.prev_tab();
            HandleResult::Consumed
        } else if key.code() == KeyCode::Char('w') && m.ctrl() {
            self.close_active();
            HandleResult::Consumed
        } else {
            HandleResult::Ignored
        }
    }

    fn draw_tab(buf: &mut dyn Drawable, tab: &Tab, x: &mut u16) {
        buf.print(Point::new(*x, 0), "│");
        *x += 1;
        buf.print(Point::new(*x, 0), &tab.label);
        *x += tab.label.len() as u16;
        if tab.closeable {
            buf.print(Point::new(*x, 0), " ×");
            *x += 2;
        }
    }

    fn draw_overflow(&self, buf: &mut dyn Drawable, avail: u16) {
        let active_w = self.tab_cell_width(self.active) + 1;
        let ind_w = format!("▾{}", self.tabs.len() - 1).len() as u16 + 1;
        let mut x: u16 = 0;
        buf.set_style(StyleId::SELECTION);
        Self::draw_tab(buf, &self.tabs[self.active], &mut x);
        let budget = avail.saturating_sub(active_w + ind_w);
        let mut shown = 1usize;
        for i in (self.active + 1)..self.tabs.len() {
            let tw = self.tab_cell_width(i);
            if tw > budget.saturating_sub(x - (active_w - 1)) {
                break;
            }
            buf.set_style(StyleId::DEFAULT);
            Self::draw_tab(buf, &self.tabs[i], &mut x);
            shown += 1;
        }
        let hidden = self.tabs.len() - shown;
        if hidden > 0 {
            let indicator = format!("▾{hidden}");
            buf.set_style(StyleId::DEFAULT);
            buf.print(Point::new(x, 0), "│");
            x += 1;
            buf.print(Point::new(x, 0), &indicator);
            x += indicator.len() as u16;
        }
        buf.set_style(StyleId::DEFAULT);
        buf.print(Point::new(x, 0), "│");
    }
}

impl LeafContent for TabBar {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        self.width = size.w();
        if self.tabs.is_empty() {
            buf.set_style(StyleId::DEFAULT);
            buf.print(Point::new(0, 0), "│");
            return;
        }
        if self.total_width() <= self.width {
            let mut x: u16 = 0;
            for (i, tab) in self.tabs.iter().enumerate() {
                let s = [StyleId::DEFAULT, StyleId::SELECTION][usize::from(i == self.active)];
                buf.set_style(s);
                Self::draw_tab(buf, tab, &mut x);
            }
            buf.set_style(StyleId::DEFAULT);
            buf.print(Point::new(x, 0), "│");
        } else {
            self.draw_overflow(buf, self.width);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => self.handle_key(key),
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::new(
            Size::new(1, 1),
            Size::new(self.total_width(), 1),
            Some(Size::new(u16::MAX, 1)),
            Stretch::new(1, 0),
        )
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
