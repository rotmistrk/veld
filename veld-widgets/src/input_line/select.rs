use crate::selectable::Selectable;

use super::InputLine;

impl Selectable for InputLine {
    fn selection(&self) -> Option<(usize, usize)> {
        self.sel_range()
    }

    fn select_range(&mut self, start: usize, end: usize) {
        self.selection_anchor = Some(start.min(self.text.len()));
        self.cursor = end.min(self.text.len());
    }

    fn clear_selection(&mut self) {
        self.selection_anchor = None;
    }

    fn selected_text(&self) -> &str {
        match self.sel_range() {
            Some((s, e)) => &self.text[s..e],
            None => "",
        }
    }

    fn delete_selection(&mut self) {
        if let Some((s, e)) = self.sel_range() {
            self.text.drain(s..e);
            self.cursor = s;
            self.selection_anchor = None;
        }
    }

    fn cut(&mut self) -> String {
        let t = self.selected_text().to_string();
        self.delete_selection();
        t
    }

    fn copy(&self) -> String {
        self.selected_text().to_string()
    }

    fn paste(&mut self, text: &str) {
        self.delete_selection();
        self.text.insert_str(self.cursor, text);
        self.cursor += text.len();
    }

    fn select_all(&mut self) {
        self.selection_anchor = Some(0);
        self.cursor = self.text.len();
    }
}
