//! Demo: Buffer compositing with wide chars, borders, and overlapping blits.
#![allow(clippy::too_many_lines, clippy::unwrap_used, clippy::expect_used)]
#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]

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

fn make_hdivider(w: u16, h: u16, div_row: u16, theme: Arc<BasicTheme>) -> Buffer {
    let mut buf = make_bordered(w, h, theme);
    let g = GlyphId::BORDER_WINDOW;
    buf.hline(div_row as i16, 1, w as i16 - 2, g);
    buf.put_char(Point::new(0, div_row), '├');
    buf.put_char(Point::new(w - 1, div_row), '┤');
    buf
}

fn make_vdivider(w: u16, h: u16, div_col: u16, theme: Arc<BasicTheme>) -> Buffer {
    let mut buf = make_bordered(w, h, theme);
    let g = GlyphId::BORDER_WINDOW;
    buf.vline(div_col as i16, 1, h as i16 - 2, g);
    buf.put_char(Point::new(div_col, 0), '┬');
    buf.put_char(Point::new(div_col, h - 1), '┴');
    buf
}

fn fill_wide_stress(buf: &mut Buffer) {
    // Wide chars at even col, odd col, adjacent to narrow, at edge
    buf.print(Point::new(0, 0), "你A好B"); // even positions
    buf.print(Point::new(1, 1), "世C界D"); // odd start
    buf.print(Point::new(0, 2), "E你F好G"); // narrow+wide mix
}

/// Generate a simple RGB gradient image (RGBA, 4 bytes per pixel).
fn generate_gradient(w: u32, h: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let r = ((x * 255) / w.max(1)) as u8;
            let g = ((y * 255) / h.max(1)) as u8;
            let b = 128u8;
            data.extend_from_slice(&[r, g, b, 255]);
        }
    }
    data
}

/// Render image at cell position using Kitty graphics protocol.
/// Falls back silently if terminal doesn't support it.
fn render_kitty_graphic(stdout: &mut io::Stdout, col: u16, row: u16, w: u32, h: u32, rgba: &[u8]) -> io::Result<()> {
    use base64::Engine;
    let encoded = base64::engine::general_purpose::STANDARD.encode(rgba);
    queue!(stdout, cursor::MoveTo(col, row))?;
    // Kitty: transmit + display in one shot, RGBA format (f=32)
    // Split into chunks of 4096 for the protocol
    let chunks: Vec<&str> = encoded
        .as_bytes()
        .chunks(4096)
        .map(|c| std::str::from_utf8(c).unwrap_or(""))
        .collect();
    for (i, chunk) in chunks.iter().enumerate() {
        let more = if i + 1 < chunks.len() {
            1
        } else {
            0
        };
        if i == 0 {
            write!(stdout, "\x1b_Gf=32,s={w},v={h},a=T,m={more};{chunk}\x1b\\")?;
        } else {
            write!(stdout, "\x1b_Gm={more};{chunk}\x1b\\")?;
        }
    }
    stdout.flush()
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

    // Buffer 5: Horizontal divider box
    let mut b5 = make_hdivider(20, 7, 3, theme.clone());
    b5.print(Point::new(1, 1), "Top half");
    b5.print(Point::new(1, 4), "Bottom half");

    // Buffer 6: Vertical divider box
    let mut b6 = make_vdivider(20, 5, 10, theme.clone());
    b6.print(Point::new(1, 2), "Left");
    b6.print(Point::new(11, 2), "Right");

    // Buffer 7: Wide char stress test with border
    let mut b7 = make_bordered(12, 5, theme.clone());
    fill_wide_stress(&mut b7);

    // Blit children — some overlapping to show connector behavior
    parent.blit(&b1, Point::new(2, 1));
    parent.blit(&b2, Point::new(15, 5));
    parent.blit(&b3, Point::new(40, 3));
    parent.blit(&b4, Point::new(50, 14));
    parent.blit(&b5, Point::new(0, 13)); // hdivider box
    parent.blit(&b6, Point::new(22, 13)); // vdivider box
    parent.blit(&b7, Point::new(44, 18)); // wide char stress

    // Wide char clipping demo: CJK text, then a narrow border blitted on top
    // covering the right half of a wide char
    let mut b8 = Buffer::new(20, 2, theme.clone());
    b8.print(Point::new(0, 0), "你好世界测试宽字符");
    b8.print(Point::new(0, 1), "你好世界测试宽字符");
    parent.blit(&b8, Point::new(58, 1));
    // Blit a 1-wide border column on top of b8's wide chars (covers right halves)
    let mut border_col = Buffer::new(1, 2, theme.clone());
    border_col.put_char(Point::new(0, 0), '│');
    border_col.put_char(Point::new(0, 1), '│');
    parent.blit(&border_col, Point::new(63, 1)); // lands on a continuation cell

    // Graphics placeholder: show "[IMG]" text where a graphic would be
    let mut b9 = make_bordered(16, 4, theme.clone());
    b9.print(Point::new(1, 1), "              ");
    b9.print(Point::new(1, 2), "              ");
    // Add actual graphic metadata
    use veld_core::compositable::{Fit, Graphic, GraphicLayer};
    use veld_core::geometry::Rect;
    let img_data = generate_gradient(14 * 8, 2 * 16); // 14 cells wide, 2 cells tall
    b9.add_graphic(GraphicLayer::new(
        Rect::new(1, 1, 14, 2),
        Rect::new(1, 1, 14, 2),
        Graphic::Rgba {
            width: 14 * 8,
            height: 2 * 16,
            data: Arc::new(img_data.clone()),
        },
        -1,
        255,
        Fit::Fill,
    ));
    parent.blit(&b9, Point::new(58, 5));

    draw_buffer(&mut stdout, &parent)?;

    // Render graphics via Kitty protocol (if terminal supports it)
    render_kitty_graphic(&mut stdout, 59, 6, 14 * 8, 2 * 16, &img_data)?;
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
