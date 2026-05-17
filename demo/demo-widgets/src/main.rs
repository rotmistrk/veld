//! Demo: All veld widgets in a single interactive screen.

mod render;

use std::io;
use std::sync::Arc;

use crossterm::event::{self, Event as CtEvent, KeyCode as CtKey, KeyModifiers};
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute};

use veld_core::buffer::Buffer;
use veld_core::compositable::Compositable;
use veld_core::drawable::{Drawable, ViewBuffer};
use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::{Point, Size};
use veld_core::leaf::LeafContent;
use veld_core::theme::BasicTheme;

use veld_widgets::{
    InputLine, ListView, SimpleTable, SimpleTree, StaticText, StringItems, TabBar, TableView, TreeNode, TreeView,
};

use render::{draw_border, flush_buffer};

const WIDGET_COUNT: usize = 6;

fn convert_key(ct: &crossterm::event::KeyEvent) -> Option<Event> {
    let code = match ct.code {
        CtKey::Char(c) => KeyCode::Char(c),
        CtKey::Enter => KeyCode::Enter,
        CtKey::Esc => KeyCode::Esc,
        CtKey::Backspace => KeyCode::Backspace,
        CtKey::Delete => KeyCode::Delete,
        CtKey::Tab => KeyCode::Tab,
        CtKey::BackTab => KeyCode::BackTab,
        CtKey::Up => KeyCode::Up,
        CtKey::Down => KeyCode::Down,
        CtKey::Left => KeyCode::Left,
        CtKey::Right => KeyCode::Right,
        CtKey::Home => KeyCode::Home,
        CtKey::End => KeyCode::End,
        CtKey::PageUp => KeyCode::PageUp,
        CtKey::PageDown => KeyCode::PageDown,
        CtKey::F(n) => KeyCode::F(n),
        _ => return None,
    };
    let mods = KeyMod::new(
        ct.modifiers.contains(KeyModifiers::CONTROL),
        ct.modifiers.contains(KeyModifiers::ALT),
        ct.modifiers.contains(KeyModifiers::SHIFT),
    );
    Some(Event::Key(KeyEvent::new(code, mods)))
}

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
    tabs.add_tab("Tab1");
    tabs.add_tab("Tab2");
    tabs.add_tab("Tab3");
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

fn run() -> io::Result<()> {
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, cursor::Hide)?;

    let theme = Arc::new(BasicTheme::default());
    let mut parent = Buffer::new(80, 22, theme.clone());
    let mut widgets = create_widgets();
    let mut focused: usize = 0;

    render_all(&mut parent, &theme, &mut widgets, focused);
    flush_buffer(&mut stdout, &parent)?;

    loop {
        let ct_ev = event::read()?;
        match ct_ev {
            CtEvent::Key(k) => {
                if k.code == CtKey::Char('q') && k.modifiers == KeyModifiers::NONE && focused != 0 {
                    break;
                }
                if k.code == CtKey::BackTab {
                    focused = (focused + WIDGET_COUNT - 1) % WIDGET_COUNT;
                    if focused == 0 {
                        let sel_all = Event::Key(KeyEvent::new(KeyCode::Char('a'), KeyMod::new(true, false, false)));
                        let _ = widgets[0].handle_event(&sel_all);
                    }
                } else if k.code == CtKey::Tab && !k.modifiers.contains(KeyModifiers::CONTROL) {
                    focused = (focused + 1) % WIDGET_COUNT;
                    // Select all in InputLine when it gains focus
                    if focused == 0 {
                        let sel_all = Event::Key(KeyEvent::new(KeyCode::Char('a'), KeyMod::new(true, false, false)));
                        let _ = widgets[0].handle_event(&sel_all);
                    }
                } else if let Some(ev) = convert_key(&k) {
                    let _ = widgets[focused].handle_event(&ev);
                }
            }
            CtEvent::Resize(_, _) => {}
            _ => continue,
        }
        render_all(&mut parent, &theme, &mut widgets, focused);
        flush_buffer(&mut stdout, &parent)?;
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
