//! Terminal rendering helpers for the demo.

use std::io::{self, Write};

use crossterm::style::{self, SetBackgroundColor, SetForegroundColor};
use crossterm::{cursor, queue};

use veld_core::buffer::Buffer;
use veld_core::compositable::Compositable;
use veld_core::drawable::Drawable;
use veld_core::geometry::Point;
use veld_core::style::{Color, GlyphId, StyleId};

pub fn to_ct_color(c: Color) -> style::Color {
    match c {
        Color::Reset | Color::Transparent => style::Color::Reset,
        Color::Ansi(n) => style::Color::AnsiValue(n),
        Color::Rgb(r, g, b) => style::Color::Rgb { r, g, b },
    }
}

pub fn flush_buffer(stdout: &mut io::Stdout, buf: &Buffer) -> io::Result<()> {
    let theme = buf.theme();
    let cells = buf.cells();
    let w = buf.width() as usize;
    for row in 0..buf.height() {
        queue!(stdout, cursor::MoveTo(0, row))?;
        for col in 0..buf.width() {
            let cell = &cells[row as usize * w + col as usize];
            if cell.width() == 0 {
                continue;
            }
            let rs = theme.resolve_style(cell.style());
            queue!(
                stdout,
                SetForegroundColor(to_ct_color(rs.fg())),
                SetBackgroundColor(to_ct_color(rs.bg())),
                style::Print(cell.ch())
            )?;
        }
    }
    stdout.flush()
}

pub fn draw_border(buf: &mut Buffer, x: u16, y: u16, w: u16, h: u16, title: &str, focused: bool) {
    let sid = if focused {
        StyleId::BORDER_FOCUSED
    } else {
        StyleId::BORDER
    };
    buf.set_style(sid);
    let glyph = GlyphId::BORDER_WINDOW;
    buf.hline(y as i16, (x + 1) as i16, (x + w - 2) as i16, glyph);
    buf.hline((y + h - 1) as i16, (x + 1) as i16, (x + w - 2) as i16, glyph);
    buf.vline(x as i16, (y + 1) as i16, (y + h - 2) as i16, glyph);
    buf.vline((x + w - 1) as i16, (y + 1) as i16, (y + h - 2) as i16, glyph);
    buf.put_char(Point::new(x, y), '┌');
    buf.put_char(Point::new(x + w - 1, y), '┐');
    buf.put_char(Point::new(x, y + h - 1), '└');
    buf.put_char(Point::new(x + w - 1, y + h - 1), '┘');
    if !title.is_empty() {
        let max_t = (w as usize).saturating_sub(4);
        let display: String = title.chars().take(max_t).collect();
        buf.print(Point::new(x + 1, y), &format!(" {display} "));
    }
}
