//! Completable implementation for InputLine.

use crate::completable::Completable;

use super::InputLine;

impl Completable for InputLine {
    fn complete(&mut self) {
        let completer = match &self.completer {
            Some(c) => c,
            None => return,
        };
        let candidates = completer.complete(&self.text, self.cursor);
        if candidates.is_empty() {
            self.completion_candidates.clear();
            self.completion_index = None;
            return;
        }
        self.completion_candidates = candidates;
        self.completion_index = Some(0);
    }

    fn next_completion(&mut self) {
        if self.completion_candidates.is_empty() {
            return;
        }
        let len = self.completion_candidates.len();
        self.completion_index = Some(match self.completion_index {
            Some(i) => (i + 1) % len,
            None => 0,
        });
    }

    fn prev_completion(&mut self) {
        if self.completion_candidates.is_empty() {
            return;
        }
        let len = self.completion_candidates.len();
        self.completion_index = Some(match self.completion_index {
            Some(0) => len - 1,
            Some(i) => i - 1,
            None => len - 1,
        });
    }

    fn accept_completion(&mut self) {
        let idx = match self.completion_index {
            Some(i) => i,
            None => {
                self.dismiss_completions();
                return;
            }
        };
        let candidate = self.completion_candidates[idx].clone();
        let start = candidate.replace_start().min(self.text.len());
        let end = candidate.replace_end().min(self.text.len());
        self.text.replace_range(start..end, candidate.text());
        self.cursor = start + candidate.text().len();
        self.selection_anchor = None;
        self.dismiss_completions();
    }

    fn dismiss_completions(&mut self) {
        self.completion_candidates.clear();
        self.completion_index = None;
    }

    fn is_completing(&self) -> bool {
        !self.completion_candidates.is_empty()
    }

    fn completion_count(&self) -> usize {
        self.completion_candidates.len()
    }

    fn completion_display(&self, index: usize) -> &str {
        self.completion_candidates.get(index).map(|c| c.display()).unwrap_or("")
    }

    fn selected_completion(&self) -> Option<usize> {
        self.completion_index
    }
}
