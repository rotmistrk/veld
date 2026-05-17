//! EditorView configuration.

/// Controls which visual features EditorView renders.
#[derive(Clone, Debug)]
pub struct EditorViewConfig {
    show_line_numbers: bool,
    show_indent_guides: bool,
    show_ruler: Option<u16>,
    show_invisible_chars: bool,
    show_current_line: bool,
    show_scrollbar_v: bool,
    show_scrollbar_h: bool,
    tab_width: u16,
}

impl EditorViewConfig {
    pub fn new() -> Self {
        Self {
            show_line_numbers: true,
            show_indent_guides: false,
            show_ruler: None,
            show_invisible_chars: false,
            show_current_line: true,
            show_scrollbar_v: true,
            show_scrollbar_h: false,
            tab_width: 4,
        }
    }

    pub fn show_line_numbers(&self) -> bool {
        self.show_line_numbers
    }
    pub fn set_line_numbers(&mut self, v: bool) {
        self.show_line_numbers = v;
    }
    pub fn show_indent_guides(&self) -> bool {
        self.show_indent_guides
    }
    pub fn set_indent_guides(&mut self, v: bool) {
        self.show_indent_guides = v;
    }
    pub fn show_ruler(&self) -> Option<u16> {
        self.show_ruler
    }
    pub fn set_ruler(&mut self, col: Option<u16>) {
        self.show_ruler = col;
    }
    pub fn show_invisible_chars(&self) -> bool {
        self.show_invisible_chars
    }
    pub fn set_invisible_chars(&mut self, v: bool) {
        self.show_invisible_chars = v;
    }
    pub fn show_current_line(&self) -> bool {
        self.show_current_line
    }
    pub fn set_current_line(&mut self, v: bool) {
        self.show_current_line = v;
    }
    pub fn show_scrollbar_v(&self) -> bool {
        self.show_scrollbar_v
    }
    pub fn set_scrollbar_v(&mut self, v: bool) {
        self.show_scrollbar_v = v;
    }
    pub fn show_scrollbar_h(&self) -> bool {
        self.show_scrollbar_h
    }
    pub fn set_scrollbar_h(&mut self, v: bool) {
        self.show_scrollbar_h = v;
    }
    pub fn tab_width(&self) -> u16 {
        self.tab_width
    }
    pub fn set_tab_width(&mut self, w: u16) {
        self.tab_width = w;
    }

    // Builder-style methods for backward compat and ergonomics.

    pub fn with_line_numbers(mut self, show: bool) -> Self {
        self.show_line_numbers = show;
        self
    }

    pub fn with_indent_guides(mut self, show: bool) -> Self {
        self.show_indent_guides = show;
        self
    }

    pub fn with_ruler(mut self, col: Option<u16>) -> Self {
        self.show_ruler = col;
        self
    }

    pub fn with_invisible_chars(mut self, show: bool) -> Self {
        self.show_invisible_chars = show;
        self
    }

    pub fn with_current_line(mut self, show: bool) -> Self {
        self.show_current_line = show;
        self
    }

    pub fn with_scrollbar(mut self, show: bool) -> Self {
        self.show_scrollbar_v = show;
        self
    }

    pub fn with_scrollbar_v(mut self, show: bool) -> Self {
        self.show_scrollbar_v = show;
        self
    }

    pub fn with_scrollbar_h(mut self, show: bool) -> Self {
        self.show_scrollbar_h = show;
        self
    }

    pub fn with_tab_width(mut self, w: u16) -> Self {
        self.tab_width = w;
        self
    }
}

impl Default for EditorViewConfig {
    fn default() -> Self {
        Self::new()
    }
}
