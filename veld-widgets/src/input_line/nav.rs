use crate::navigable::Navigable;

use super::InputLine;

impl Navigable for InputLine {
    fn navigate_up(&mut self) {
        let entries_len = match &self.history {
            Some(h) => h.entries().len(),
            None => return,
        };
        if entries_len == 0 {
            return;
        }
        match self.history_index {
            None => {
                self.stashed_text = self.text.clone();
                self.history_index = Some(entries_len - 1);
            }
            Some(i) if i > 0 => {
                self.history_index = Some(i - 1);
            }
            _ => return,
        }
        if let Some(h) = &self.history {
            if let Some(idx) = self.history_index {
                let entry = h.entries()[idx].clone();
                self.set_text(&entry);
            }
        }
    }

    fn navigate_down(&mut self) {
        let entries_len = match &self.history {
            Some(h) => h.entries().len(),
            None => return,
        };
        match self.history_index {
            Some(i) if i + 1 < entries_len => {
                self.history_index = Some(i + 1);
                if let Some(h) = &self.history {
                    let entry = h.entries()[i + 1].clone();
                    self.set_text(&entry);
                }
            }
            Some(_) => {
                self.history_index = None;
                let stashed = self.stashed_text.clone();
                self.set_text(&stashed);
                self.stashed_text.clear();
            }
            None => {}
        }
    }

    fn commit_to_history(&mut self) {
        let text = self.text.clone();
        if let Some(h) = &mut self.history {
            h.push(text);
        }
        self.history_index = None;
        self.stashed_text.clear();
    }

    fn is_navigating(&self) -> bool {
        self.history_index.is_some()
    }

    fn cancel_navigation(&mut self) {
        if self.history_index.is_some() {
            let stashed = self.stashed_text.clone();
            self.set_text(&stashed);
            self.history_index = None;
            self.stashed_text.clear();
        }
    }
}
