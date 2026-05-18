//! Demo: All veld widgets in a single interactive screen.
#![allow(clippy::too_many_lines, clippy::unwrap_used, clippy::expect_used)]

use std::io;
use std::sync::Arc;
use std::time::Duration;

use veld_core::backend::Backend;
use veld_core::buffer::Buffer;
use veld_core::compositable::Compositable;
use veld_core::drawable::{Drawable, ViewBuffer};
use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::{Point, Size};
use veld_core::leaf::LeafContent;
use veld_core::style::{GlyphId, StyleId};
use veld_core::theme::BasicTheme;
use veld_render::CrosstermBackend;

use veld_widgets::{
    InputLine, ListView, SimpleTable, SimpleTree, StaticText, StringItems, TabBar, TableView, TreeNode, TreeView,
};

const WIDGET_COUNT: usize = 6;

struct Panel {
    title: &'static str,
    x: u16,
    y: u16,
    w: u16,
    h: u16,
}

const PANELS: [Panel; WIDGET_COUNT] = [
    Panel {
        title: "InputLine",
        x: 0,
        y: 0,
        w: 38,
        h: 3,
    },
    Panel {
        title: "TabBar",
        x: 40,
        y: 0,
        w: 38,
        h: 3,
    },
    Panel {
        title: "ListView",
        x: 0,
        y: 4,
        w: 38,
        h: 8,
    },
    Panel {
        title: "TableView",
        x: 40,
        y: 4,
        w: 38,
        h: 8,
    },
    Panel {
        title: "TreeView",
        x: 0,
        y: 13,
        w: 38,
        h: 8,
    },
    Panel {
        title: "Info",
        x: 40,
        y: 13,
        w: 38,
        h: 8,
    },
];

fn draw_border(buf: &mut Buffer, x: u16, y: u16, w: u16, h: u16, title: &str, focused: bool) {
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

fn render_all(parent: &mut Buffer, theme: &Arc<BasicTheme>, widgets: &mut [Box<dyn LeafContent>], focused: usize) {
    parent.fill_rect(0, 0, parent.width(), parent.height(), ' ');
    for (i, panel) in PANELS.iter().enumerate() {
        let inner_w = panel.w - 2;
        let inner_h = panel.h - 2;
        let mut wbuf = Buffer::new(inner_w, inner_h, theme.clone());
        widgets[i].draw(&mut wbuf, Size::new(inner_w, inner_h), i == focused);
        draw_border(parent, panel.x, panel.y, panel.w, panel.h, panel.title, i == focused);
        parent.blit(&wbuf, Point::new(panel.x + 1, panel.y + 1));
    }
}

fn create_widgets() -> Vec<Box<dyn LeafContent>> {
    let input = InputLine::with_text("hello world");
    let mut tabs = TabBar::new();
    tabs.add_tab("Tab1", false);
    tabs.add_tab("Tab2", false);
    tabs.add_tab("Tab3", false);
    let fruits = [
        "Apple",
        "Banana",
        "Cherry",
        "Date",
        "Elderberry",
        "Fig",
        "Grape",
        "Honeydew",
    ];
    let list = ListView::new(Box::new(StringItems::new(
        fruits.iter().map(|s| s.to_string()).collect(),
    )));
    let table_data = SimpleTable::with_rows(
        vec![
            vec!["file.rs".into(), "1.2k".into(), "Rust".into()],
            vec!["main.go".into(), "3.4k".into(), "Go".into()],
            vec!["app.ts".into(), "2.1k".into(), "TypeScript".into()],
            vec!["lib.py".into(), "0.8k".into(), "Python".into()],
        ],
        3,
    );
    let table = TableView::new(Box::new(table_data), &["Name", "Size", "Type"], &[10, 6, 12]);
    let tree_nodes = vec![
        TreeNode::new("src", 0, true),
        TreeNode::new("main.rs", 1, false),
        TreeNode::new("lib", 1, true),
        TreeNode::new("mod.rs", 2, false),
        TreeNode::new("utils.rs", 2, false),
        TreeNode::new("tests", 0, true),
        TreeNode::new("test_main.rs", 1, false),
    ];
    let tree = TreeView::new(Box::new(SimpleTree::new(tree_nodes)));
    let info = StaticText::new(
        "Tab/Shift+Tab: switch widget\n\
         Type in InputLine\n\
         ↑↓ in lists/tree/table\n\
         ←→ expand/collapse tree\n\
         ←→ switch tabs\n\
         q: quit",
    );
    vec![
        Box::new(input),
        Box::new(tabs),
        Box::new(list),
        Box::new(table),
        Box::new(tree),
        Box::new(info),
    ]
}

fn select_all_input(widgets: &mut [Box<dyn LeafContent>]) {
    let ev = Event::Key(KeyEvent::new(KeyCode::Char('a'), KeyMod::new(true, false, false)));
    let _ = widgets[0].handle_event(&ev);
}

fn run() -> io::Result<()> {
    let mut backend = CrosstermBackend::new()?;
    backend.enter();

    let theme = Arc::new(BasicTheme::default());
    let info = backend.display_info();
    let mut parent = Buffer::new(info.cells().w(), info.cells().h(), theme.clone());
    let mut widgets = create_widgets();
    let mut focused: usize = 0;

    render_all(&mut parent, &theme, &mut widgets, focused);
    backend.flush(&parent, theme.as_ref());

    loop {
        let Some(event) = backend.poll_event(Duration::from_millis(50)) else {
            continue;
        };
        match &event {
            Event::Key(k) => {
                if k.code() == KeyCode::Char('q') && k.modifiers() == KeyMod::default() && focused != 0 {
                    break;
                }
                if k.code() == KeyCode::BackTab {
                    focused = (focused + WIDGET_COUNT - 1) % WIDGET_COUNT;
                    if focused == 0 {
                        select_all_input(&mut widgets);
                    }
                } else if k.code() == KeyCode::Tab && !k.modifiers().ctrl() {
                    focused = (focused + 1) % WIDGET_COUNT;
                    if focused == 0 {
                        select_all_input(&mut widgets);
                    }
                } else {
                    let _ = widgets[focused].handle_event(&event);
                }
            }
            Event::Resize(w, h) => {
                parent = Buffer::new(*w, *h, theme.clone());
                backend.invalidate();
            }
            _ => continue,
        }
        render_all(&mut parent, &theme, &mut widgets, focused);
        backend.flush(&parent, theme.as_ref());
    }

    backend.leave();
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
