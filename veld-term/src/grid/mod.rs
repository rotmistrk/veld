//! TermGrid — VTE-based terminal emulator (cell grid + scrollback).
//!
//! Feeds bytes through vte::Parser, maintains a cell grid, cursor state,
//! scroll region, and scrollback buffer.

mod performer;
#[cfg(test)]
mod tests;

use std::collections::VecDeque;

use veld_core::style::StyleId;

/// A single terminal cell.
#[derive(Clone, Copy, Debug)]
pub struct TCell {
    pub ch: char,
    pub style: StyleId,
    pub width: u8,
}

impl Default for TCell {
    fn default() -> Self {
        Self {
            ch: ' ',
            style: StyleId::DEFAULT,
            width: 1,
        }
    }
}

/// Terminal grid with VTE parser, cursor, and scrollback.
pub struct TermGrid {
    pub(crate) cols: u16,
    pub(crate) rows: u16,
    pub(crate) grid: Vec<Vec<TCell>>,
    pub(crate) scrollback: VecDeque<Vec<TCell>>,
    pub(crate) scrollback_limit: usize,
    pub(crate) cursor_x: u16,
    pub(crate) cursor_y: u16,
    pub(crate) cursor_visible: bool,
    parser: vte::Parser,
    pub(crate) responses: Vec<Vec<u8>>,
    pub(crate) title: Option<String>,
}

impl TermGrid {
    pub fn new(cols: u16, rows: u16, scrollback_limit: usize) -> Self {
        let grid = vec![vec![TCell::default(); cols as usize]; rows as usize];
        Self {
            cols,
            rows,
            grid,
            scrollback: VecDeque::new(),
            scrollback_limit,
            cursor_x: 0,
            cursor_y: 0,
            cursor_visible: true,
            parser: vte::Parser::new(),
            responses: Vec::new(),
            title: None,
        }
    }

    /// Feed raw bytes from PTY output through the VTE parser.
    pub fn process(&mut self, data: &[u8]) {
        // Split borrow: parser is separate from grid state
        let parser = &mut self.parser;
        let mut perf = performer::Performer {
            grid: &mut self.grid,
            scrollback: &mut self.scrollback,
            scrollback_limit: self.scrollback_limit,
            cols: self.cols,
            rows: self.rows,
            cursor_x: &mut self.cursor_x,
            cursor_y: &mut self.cursor_y,
            cursor_visible: &mut self.cursor_visible,
            responses: &mut self.responses,
            title: &mut self.title,
        };
        for &byte in data {
            parser.advance(&mut perf, byte);
        }
    }

    /// Resize the grid.
    pub fn resize(&mut self, cols: u16, rows: u16) {
        self.cols = cols;
        self.rows = rows;
        self.grid.resize(rows as usize, vec![TCell::default(); cols as usize]);
        for row in &mut self.grid {
            row.resize(cols as usize, TCell::default());
        }
        self.cursor_x = self.cursor_x.min(cols.saturating_sub(1));
        self.cursor_y = self.cursor_y.min(rows.saturating_sub(1));
    }

    pub fn cols(&self) -> u16 {
        self.cols
    }
    pub fn rows(&self) -> u16 {
        self.rows
    }
    pub fn cursor(&self) -> (u16, u16) {
        (self.cursor_x, self.cursor_y)
    }
    pub fn cursor_visible(&self) -> bool {
        self.cursor_visible
    }
    pub fn scrollback_len(&self) -> usize {
        self.scrollback.len()
    }

    /// Get a grid line (0 = top of visible area).
    pub fn line(&self, y: usize) -> Option<&[TCell]> {
        self.grid.get(y).map(|v| v.as_slice())
    }

    /// Get a scrollback line (0 = most recent scrolled-off line).
    pub fn scrollback_line(&self, offset: usize) -> Option<&[TCell]> {
        let idx = self.scrollback.len().checked_sub(offset + 1)?;
        self.scrollback.get(idx).map(|v| v.as_slice())
    }

    /// Drain pending responses (DA1, CPR) to write back to PTY.
    pub fn drain_responses(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.responses)
    }

    /// Take the latest OSC title if set.
    pub fn take_title(&mut self) -> Option<String> {
        self.title.take()
    }

    /// Extract text content (for MCP snapshot).
    pub fn content_text(&self, max_lines: usize) -> String {
        let mut lines = Vec::new();
        let start = self.grid.len().saturating_sub(max_lines);
        for row in &self.grid[start..] {
            let s: String = row.iter().map(|c| c.ch).collect();
            lines.push(s.trim_end().to_owned());
        }
        lines.join("\n")
    }
}
