//! Crossterm-based terminal backend.

use std::io::{self, Write};
use std::time::Duration;

use crossterm::event::{DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture};
use crossterm::style::{self, SetAttribute, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute, queue};

use veld_core::backend::{Backend, CellMetrics, DisplayInfo};
use veld_core::cell::Cell;
use veld_core::compositable::Compositable;
use veld_core::event::Event;
use veld_core::geometry::Size;
use veld_core::style::ResolvedStyle;
use veld_core::theme::Theme;

use crate::event_convert::convert_event;
use crate::style_convert::{to_ct_attributes, to_ct_color};

/// Terminal backend using crossterm.
pub struct CrosstermBackend {
    stdout: io::Stdout,
    size: Size,
    prev_cells: Vec<Cell>,
    invalidated: bool,
    wake_read: veld_platform::pipe_waker::WakePipeRead,
    waker: veld_platform::pipe_waker::PipeWaker,
}

impl CrosstermBackend {
    pub fn new() -> io::Result<Self> {
        let (w, h) = terminal::size()?;
        let (wake_read, waker) = veld_platform::pipe_waker::create_pipe();
        Ok(Self {
            stdout: io::stdout(),
            size: Size::new(w, h),
            prev_cells: Vec::new(),
            invalidated: true,
            wake_read,
            waker,
        })
    }
}

impl CrosstermBackend {
    fn emit_style(&mut self, resolved: &ResolvedStyle, cur: &mut Option<ResolvedStyle>) {
        if cur.as_ref() == Some(resolved) {
            return;
        }
        let _ = queue!(
            self.stdout,
            SetAttribute(style::Attribute::Reset),
            SetForegroundColor(to_ct_color(resolved.fg())),
            SetBackgroundColor(to_ct_color(resolved.bg())),
            style::SetAttributes(to_ct_attributes(resolved.attrs()))
        );
        *cur = Some(*resolved);
    }
}

impl Backend for CrosstermBackend {
    fn enter(&mut self) {
        let _ = terminal::enable_raw_mode();
        let _ = execute!(
            self.stdout,
            EnterAlternateScreen,
            EnableMouseCapture,
            EnableBracketedPaste,
            cursor::Hide
        );
        if let Ok((w, h)) = terminal::size() {
            self.size = Size::new(w, h);
        }
    }

    fn leave(&mut self) {
        let _ = execute!(
            self.stdout,
            cursor::Show,
            DisableMouseCapture,
            DisableBracketedPaste,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }

    fn display_info(&self) -> DisplayInfo {
        DisplayInfo::new(self.size, CellMetrics::default(), 96)
    }

    fn flush(&mut self, output: &dyn Compositable, theme: &dyn Theme) {
        let cells = output.cells();
        let w = output.width() as usize;
        let full = self.invalidated || self.prev_cells.len() != cells.len();
        self.invalidated = false;

        let mut cur_style: Option<ResolvedStyle> = None;
        let mut cur_col: u16 = u16::MAX;
        let mut cur_row: u16 = u16::MAX;

        for (i, cell) in cells.iter().enumerate() {
            if cell.width() == 0 {
                continue;
            }
            if !full && self.prev_cells.get(i) == Some(cell) {
                continue;
            }
            let row = u16::try_from(i / w).unwrap_or(u16::MAX);
            let col = u16::try_from(i % w).unwrap_or(u16::MAX);

            if row != cur_row || col != cur_col {
                let _ = queue!(self.stdout, cursor::MoveTo(col, row));
            }

            let resolved = theme.resolve_style(cell.style());
            self.emit_style(&resolved, &mut cur_style);
            let _ = queue!(self.stdout, style::Print(cell.ch()));
            cur_col = col + cell.width() as u16;
            cur_row = row;
        }

        self.prev_cells = cells.to_vec();
        let _ = self.stdout.flush();
    }

    fn poll_event(&mut self, timeout: Duration) -> Option<Event> {
        use veld_platform::poll::{poll_fds, PollResult};

        let result = poll_fds(0, self.wake_read.fd(), timeout);
        match result {
            PollResult::Timeout => None,
            PollResult::Wake => {
                self.wake_read.drain();
                None // Return None = "woke up, no input event" — caller checks queues
            }
            PollResult::Input | PollResult::Both => {
                if result == PollResult::Both {
                    self.wake_read.drain();
                }
                // stdin is ready — read the crossterm event
                let ct = crossterm::event::read().ok()?;
                if let crossterm::event::Event::Resize(w, h) = &ct {
                    self.size = Size::new(*w, *h);
                }
                convert_event(ct)
            }
        }
    }

    fn invalidate(&mut self) {
        self.invalidated = true;
    }

    fn supports_graphics(&self) -> bool {
        let check = |var: &str| std::env::var(var).ok().map(|v| v.to_lowercase()).unwrap_or_default();
        let term = check("TERM");
        let prog = check("TERM_PROGRAM");
        term.contains("kitty") || prog.contains("kitty") || prog.contains("wezterm") || prog.contains("ghostty")
    }

    fn waker(&self) -> Option<std::sync::Arc<dyn veld_core::waker::Waker>> {
        Some(std::sync::Arc::new(self.waker.clone()))
    }
}
