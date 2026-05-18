//! TerminalView — LeafContent widget rendering a live PTY terminal.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::SizeHint;
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use crate::grid::TermGrid;
use crate::key_encode::key_to_bytes;
use crate::session::PtySession;

fn sat_u16(v: usize) -> u16 {
    u16::try_from(v).unwrap_or(u16::MAX)
}

/// Terminal widget backed by a real PTY process.
pub struct TerminalView {
    grid: TermGrid,
    session: Option<PtySession>,
    title: String,
    prev_cols: u16,
    prev_rows: u16,
    scroll_offset: usize,
    exited: bool,
}

impl TerminalView {
    /// Create from an existing session.
    pub fn new(session: PtySession, cols: u16, rows: u16, title: &str) -> Self {
        Self {
            grid: TermGrid::new(cols, rows, 2000),
            session: Some(session),
            title: title.to_owned(),
            prev_cols: cols,
            prev_rows: rows,
            scroll_offset: 0,
            exited: false,
        }
    }

    /// Spawn a shell terminal.
    pub fn spawn_shell() -> std::io::Result<Self> {
        let session = PtySession::spawn_shell(80, 24)?;
        Ok(Self::new(session, 80, 24, "Shell"))
    }

    /// Spawn a command.
    pub fn spawn_command(
        cmd: &str,
        args: &[&str],
        cwd: &std::path::Path,
        envs: &[(&str, &str)],
    ) -> std::io::Result<Self> {
        let session = PtySession::spawn_with_env(cmd, args, cwd, 80, 24, envs)?;
        Ok(Self::new(session, 80, 24, cmd))
    }

    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn is_exited(&self) -> bool {
        self.exited
    }

    /// Get terminal content as text (for MCP snapshot).
    pub fn content_text(&self, max_lines: usize) -> String {
        self.grid.content_text(max_lines)
    }

    fn poll_and_feed(&mut self) {
        if self.exited {
            return;
        }
        let Some(session) = self.session.as_ref() else {
            return;
        };
        if let Some(data) = session.poll() {
            self.grid.process(&data);
            self.scroll_offset = 0;
        } else if !session.is_alive() {
            self.exited = true;
            self.title = format!("{} [exited]", self.title);
            self.session = None;
            return;
        }
        // Write back responses (DA1, CPR)
        if let Some(session) = self.session.as_ref() {
            for resp in self.grid.drain_responses() {
                session.write(&resp);
            }
        }
        if let Some(osc_title) = self.grid.take_title() {
            self.title = osc_title;
        }
    }

    fn handle_resize(&mut self, size: Size) {
        let cols = size.w();
        let rows = size.h();
        if cols > 0 && rows > 0 && (cols != self.prev_cols || rows != self.prev_rows) {
            self.prev_cols = cols;
            self.prev_rows = rows;
            self.grid.resize(cols, rows);
            if let Some(session) = &self.session {
                session.resize(cols, rows);
            }
        }
    }
}

impl LeafContent for TerminalView {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        self.handle_resize(size);
        self.poll_and_feed();

        let w = size.w();
        let h = size.h();
        if w == 0 || h == 0 {
            return;
        }

        buf.set_style(StyleId::DEFAULT);
        let rh = self.grid.rows().min(h);
        let rw = self.grid.cols().min(w);

        if self.scroll_offset == 0 {
            for y in 0..rh {
                if let Some(line) = self.grid.line(y as usize) {
                    for (x, tc) in line.iter().enumerate().take(rw as usize) {
                        if tc.width > 0 {
                            buf.set_style(tc.style);
                            buf.put_char(Point::new(sat_u16(x), y), tc.ch);
                        }
                    }
                }
            }
            // Draw cursor
            if self.grid.cursor_visible() && !self.exited {
                let (cx, cy) = self.grid.cursor();
                if cx < w && cy < h {
                    buf.set_style(StyleId::CURSOR);
                    buf.put_char(Point::new(cx, cy), ' ');
                }
            }
        } else {
            self.draw_scrollback(buf, rw, rh);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => self.handle_key(key),
            Event::Paste(text) => {
                if let Some(session) = self.session.as_ref() {
                    session.write(b"\x1b[200~");
                    session.write(text.as_bytes());
                    session.write(b"\x1b[201~");
                }
                HandleResult::Consumed
            }
            Event::Resize(w, h) => {
                self.handle_resize(Size::new(*w, *h));
                HandleResult::Consumed
            }
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::default()
    }
    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}

impl TerminalView {
    fn handle_key(&mut self, key: &veld_core::event::KeyEvent) -> HandleResult {
        if self.exited {
            return HandleResult::Consumed;
        }
        if key.code() == KeyCode::PageUp {
            let max = self.grid.scrollback_len();
            let page = (self.prev_rows as usize).saturating_sub(1).max(1);
            self.scroll_offset = (self.scroll_offset + page).min(max);
            return HandleResult::Consumed;
        }
        if key.code() == KeyCode::PageDown {
            let page = (self.prev_rows as usize).saturating_sub(1).max(1);
            self.scroll_offset = self.scroll_offset.saturating_sub(page);
            return HandleResult::Consumed;
        }
        if self.scroll_offset > 0 {
            self.scroll_offset = 0;
        }
        if let Some(bytes) = key_to_bytes(key) {
            if let Some(session) = self.session.as_ref() {
                session.write(&bytes);
            }
            HandleResult::Consumed
        } else {
            HandleResult::Ignored
        }
    }

    fn draw_scrollback(&self, buf: &mut dyn Drawable, rw: u16, rh: u16) {
        for y in 0..rh {
            let offset = self.scroll_offset.saturating_sub(y as usize);
            if let Some(line) = self.grid.scrollback_line(offset) {
                for (x, tc) in line.iter().enumerate().take(rw as usize) {
                    if tc.width > 0 {
                        buf.set_style(tc.style);
                        buf.put_char(Point::new(sat_u16(x), y), tc.ch);
                    }
                }
            }
        }
    }
}
