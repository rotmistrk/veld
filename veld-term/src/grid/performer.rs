//! VTE Performer — translates parsed escape sequences into grid mutations.

use veld_core::style::StyleId;

use super::TCell;

/// Performer borrows TermGrid fields for VTE callbacks.
pub(crate) struct Performer<'a> {
    pub(crate) grid: &'a mut Vec<Vec<TCell>>,
    pub(crate) scrollback: &'a mut std::collections::VecDeque<Vec<TCell>>,
    pub(crate) scrollback_limit: usize,
    pub(crate) cols: u16,
    pub(crate) rows: u16,
    pub(crate) cursor_x: &'a mut u16,
    pub(crate) cursor_y: &'a mut u16,
    pub(crate) cursor_visible: &'a mut bool,
    pub(crate) responses: &'a mut Vec<Vec<u8>>,
    pub(crate) title: &'a mut Option<String>,
}

impl<'a> Performer<'a> {
    fn scroll_up(&mut self) {
        if !self.grid.is_empty() {
            let line = self.grid.remove(0);
            if self.scrollback.len() >= self.scrollback_limit {
                self.scrollback.pop_front();
            }
            self.scrollback.push_back(line);
            self.grid.push(vec![TCell::default(); self.cols as usize]);
        }
    }
}

impl<'a> vte::Perform for Performer<'a> {
    fn print(&mut self, ch: char) {
        let x = *self.cursor_x as usize;
        let y = *self.cursor_y as usize;
        if y < self.grid.len() && x < self.cols as usize {
            let w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1);
            let w8 = u8::try_from(w).unwrap_or(2);
            self.grid[y][x] = TCell {
                ch,
                style: StyleId::DEFAULT,
                width: w8,
            };
            if w == 2 && x + 1 < self.cols as usize {
                self.grid[y][x + 1] = TCell {
                    ch: ' ',
                    style: StyleId::DEFAULT,
                    width: 0,
                };
            }
            let advance = u16::try_from(w).unwrap_or(1);
            *self.cursor_x += advance;
        }
        if *self.cursor_x >= self.cols {
            *self.cursor_x = 0;
            *self.cursor_y += 1;
            if *self.cursor_y >= self.rows {
                *self.cursor_y = self.rows - 1;
                self.scroll_up();
            }
        }
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' => {
                *self.cursor_y += 1;
                if *self.cursor_y >= self.rows {
                    *self.cursor_y = self.rows - 1;
                    self.scroll_up();
                }
            }
            b'\r' => *self.cursor_x = 0,
            8 => *self.cursor_x = self.cursor_x.saturating_sub(1),
            b'\t' => {
                let next = (*self.cursor_x / 8 + 1) * 8;
                *self.cursor_x = next.min(self.cols - 1);
            }
            _ => {}
        }
    }

    fn csi_dispatch(&mut self, params: &vte::Params, _intermediates: &[u8], _ignore: bool, action: char) {
        let p = |i: usize| -> u16 {
            params
                .iter()
                .nth(i)
                .and_then(|s| s.first().copied())
                .unwrap_or(0)
                .max(1)
        };
        let p0 = |i: usize| -> u16 { params.iter().nth(i).and_then(|s| s.first().copied()).unwrap_or(0) };
        match action {
            'A' => *self.cursor_y = self.cursor_y.saturating_sub(p(0)),
            'B' => *self.cursor_y = (*self.cursor_y + p(0)).min(self.rows - 1),
            'C' => *self.cursor_x = (*self.cursor_x + p(0)).min(self.cols - 1),
            'D' => *self.cursor_x = self.cursor_x.saturating_sub(p(0)),
            'H' | 'f' => {
                *self.cursor_y = p(0).saturating_sub(1).min(self.rows - 1);
                *self.cursor_x = p(1).saturating_sub(1).min(self.cols - 1);
            }
            'J' => self.erase_display(p0(0)),
            'K' => self.erase_line(p0(0)),
            'n' if p0(0) == 6 => {
                let resp = format!("\x1b[{};{}R", *self.cursor_y + 1, *self.cursor_x + 1);
                self.responses.push(resp.into_bytes());
            }
            'c' => self.responses.push(b"\x1b[?1;2c".to_vec()),
            'l' | 'h' if p0(0) == 25 => *self.cursor_visible = action == 'h',
            _ => {}
        }
    }

    fn osc_dispatch(&mut self, params: &[&[u8]], _bell_terminated: bool) {
        if params.len() >= 2 && (params[0] == b"0" || params[0] == b"2") {
            if let Ok(t) = std::str::from_utf8(params[1]) {
                *self.title = Some(t.to_owned());
            }
        }
    }

    fn hook(&mut self, _: &vte::Params, _: &[u8], _: bool, _: char) {}
    fn unhook(&mut self) {}
    fn put(&mut self, _: u8) {}
    fn esc_dispatch(&mut self, _: &[u8], _: bool, _: u8) {}
}

impl<'a> Performer<'a> {
    fn erase_display(&mut self, mode: u16) {
        let y = *self.cursor_y as usize;
        let x = *self.cursor_x as usize;
        match mode {
            0 => {
                if y < self.grid.len() {
                    for cell in &mut self.grid[y][x..] {
                        *cell = TCell::default();
                    }
                    for row in &mut self.grid[y + 1..] {
                        for cell in row.iter_mut() {
                            *cell = TCell::default();
                        }
                    }
                }
            }
            2 | 3 => {
                for row in self.grid.iter_mut() {
                    for cell in row.iter_mut() {
                        *cell = TCell::default();
                    }
                }
            }
            _ => {}
        }
    }

    fn erase_line(&mut self, mode: u16) {
        let y = *self.cursor_y as usize;
        let x = *self.cursor_x as usize;
        if y >= self.grid.len() {
            return;
        }
        match mode {
            0 => {
                for cell in &mut self.grid[y][x..] {
                    *cell = TCell::default();
                }
            }
            1 => {
                let end = x.min(self.grid[y].len().saturating_sub(1));
                for cell in &mut self.grid[y][..=end] {
                    *cell = TCell::default();
                }
            }
            2 => {
                for cell in &mut self.grid[y] {
                    *cell = TCell::default();
                }
            }
            _ => {}
        }
    }
}
