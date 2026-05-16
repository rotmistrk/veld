//! Demo: Buffer compositing with wide chars, borders, and overlapping blits.

use std::io::{self, Write};
use std::sync::Arc;

use crossterm::event::{self, Event};
use crossterm::style::{self, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute, queue};

use veld_core::buffer::Buffer;
use veld_core::compositable::Compositable;
use veld_core::drawable::{Drawable, ViewBuffer};
use veld_core::geometry::Point;
use veld_core::style::{Color, GlyphId};
use veld_core::theme::BasicTheme;

fn to_crossterm_color(c: Color) -> style::Color {
    match c {
        Color::Reset | Color::Transparent => style::Color::Reset,
        Color::Ansi(n) => style::Color::AnsiValue(n),
        Color::Rgb(r, g, b) => style::Color::Rgb { r, g, b },
    }
}

fn draw_buffer(stdout: &mut io::Stdout, buf: &Buffer) -> io::Result<()> {
    let theme = buf.theme();
    let cells = buf.cells();
    let w = buf.width() as usize;
    for row in 0..buf.height() {
        queue!(stdout, cursor::MoveTo(0, row))?;
        for col in 0..buf.width() {
            let cell = &cells[row as usize * w + col as usize];
            if cell.width() == 0 {
                continue; // skip continuation cells
            }
            let rs = theme.resolve_style(cell.style());
            queue!(
                stdout,
                SetForegroundColor(to_crossterm_color(rs.fg())),
                SetBackgroundColor(to_crossterm_color(rs.bg())),
                style::Print(cell.ch())
            )?;
        }
    }
    stdout.flush()
}

fn make_bordered(w: u16, h: u16, theme: Arc<BasicTheme>) -> Buffer {
    let mut buf = Buffer::new(w, h, theme);
    let glyph = GlyphId::BORDER_WINDOW;
    // Lines exclude corners
    buf.hline(0, 1, w as i16 - 2, glyph);
    buf.hline(h as i16 - 1, 1, w as i16 - 2, glyph);
    buf.vline(0, 1, h as i16 - 2, glyph);
    buf.vline(w as i16 - 1, 1, h as i16 - 2, glyph);
    // Explicit corners
    buf.put_char(Point::new(0, 0), '┌');
    buf.put_char(Point::new(w - 1, 0), '┐');
    buf.put_char(Point::new(0, h - 1), '└');
    buf.put_char(Point::new(w - 1, h - 1), '┘');
    buf
}

fn fill_latin(buf: &mut Buffer) {
    let text = "Hello, Veld TUI framework!";
    for row in 1..buf.height().saturating_sub(1) {
        buf.print(Point::new(1, row), text);
    }
}

fn fill_cjk(buf: &mut Buffer) {
    let text = "你好世界测试宽字";
    for row in 1..buf.height().saturating_sub(1) {
        buf.print(Point::new(1, row), text);
    }
}

fn fill_mixed(buf: &mut Buffer) {
    let lines = ["Ελληνικά mixed", "עברית text here", "Кириллица тест"];
    for (i, line) in lines.iter().enumerate() {
        let row = 1 + i as u16;
        if row < buf.height().saturating_sub(1) {
            buf.print(Point::new(1, row), line);
        }
    }
}

fn fill_stress(buf: &mut Buffer) {
    // Wide chars at edges to stress-test clipping
    let text = "你好世界你好世界你好";
    buf.print(Point::new(0, 0), text);
}

fn run() -> io::Result<()> {
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, cursor::Hide)?;

    let theme = Arc::new(BasicTheme::default());
    let mut parent = Buffer::new(80, 24, theme.clone());
    parent.fill_rect(0, 0, 80, 24, ' ');

    // Buffer 1: Latin with border
    let mut b1 = make_bordered(30, 8, theme.clone());
    fill_latin(&mut b1);

    // Buffer 2: CJK with border
    let mut b2 = make_bordered(24, 7, theme.clone());
    fill_cjk(&mut b2);

    // Buffer 3: Mixed scripts
    let mut b3 = make_bordered(22, 6, theme.clone());
    fill_mixed(&mut b3);

    // Buffer 4: Stress test (wide chars at edges, no border)
    let mut b4 = Buffer::new(9, 3, theme.clone());
    fill_stress(&mut b4);

    // Blit children at overlapping positions
    parent.blit(&b1, Point::new(2, 1));
    parent.blit(&b2, Point::new(15, 5));
    parent.blit(&b3, Point::new(40, 3));
    parent.blit(&b4, Point::new(50, 14));

    draw_buffer(&mut stdout, &parent)?;
    // Wait for keypress
    loop {
        if let Event::Key(_) = event::read()? {
            break;
        }
    }

    execute!(stdout, cursor::Show, LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
