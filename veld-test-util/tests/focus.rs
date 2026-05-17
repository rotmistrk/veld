//! Integration tests for FocusStrategy wired into GroupCore dispatch.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::focus::SpatialFocus;
use veld_core::geometry::Size;
use veld_core::group::GroupCore;
use veld_core::layout::{FixedLayout, Orientation, StackLayout};
use veld_core::style::{GlyphId, StyleId};
use veld_core::theme::BasicTheme;
use veld_core::view::View;

use veld_widgets::InputLine;

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn shift_tab() -> Event {
    Event::Key(KeyEvent::new(KeyCode::BackTab, KeyMod::default()))
}

#[test]
fn linear_focus_tab_cycles_forward() {
    let mut group = GroupCore::new(
        (),
        Box::new(StackLayout::new(
            Orientation::Horizontal,
            0,
            GlyphId::BORDER_SPLIT,
            StyleId::BORDER,
        )),
        theme(),
    );
    group.add_child(0, Box::new(veld_core::leaf::Leaf::new(InputLine::new(), theme())));
    group.add_child(0, Box::new(veld_core::leaf::Leaf::new(InputLine::new(), theme())));
    group.add_child(0, Box::new(veld_core::leaf::Leaf::new(InputLine::new(), theme())));
    group.resize(Size::new(60, 5));
    group.select();

    // Initially focused on 0
    assert_eq!(group.focused_idx(), 0);

    // Tab → 1
    group.handle_event(&key(KeyCode::Tab));
    assert_eq!(group.focused_idx(), 1);

    // Tab → 2
    group.handle_event(&key(KeyCode::Tab));
    assert_eq!(group.focused_idx(), 2);

    // Tab → wraps to 0
    group.handle_event(&key(KeyCode::Tab));
    assert_eq!(group.focused_idx(), 0);
}

#[test]
fn linear_focus_backtab_cycles_backward() {
    let mut group = GroupCore::new(
        (),
        Box::new(StackLayout::new(
            Orientation::Horizontal,
            0,
            GlyphId::BORDER_SPLIT,
            StyleId::BORDER,
        )),
        theme(),
    );
    group.add_child(0, Box::new(veld_core::leaf::Leaf::new(InputLine::new(), theme())));
    group.add_child(0, Box::new(veld_core::leaf::Leaf::new(InputLine::new(), theme())));
    group.resize(Size::new(40, 5));
    group.select();

    // BackTab from 0 → wraps to 1
    group.handle_event(&shift_tab());
    assert_eq!(group.focused_idx(), 1);

    // BackTab from 1 → 0
    group.handle_event(&shift_tab());
    assert_eq!(group.focused_idx(), 0);
}

#[test]
fn spatial_focus_arrows_move_to_nearest() {
    let mut group = GroupCore::new(
        (),
        Box::new(FixedLayout::new(vec![
            veld_core::geometry::Point::new(0, 0),
            veld_core::geometry::Point::new(20, 0),
            veld_core::geometry::Point::new(0, 5),
            veld_core::geometry::Point::new(20, 5),
        ])),
        theme(),
    );
    group.set_focus_strategy(Box::new(SpatialFocus::new()));
    group.add_child(0, Box::new(veld_core::leaf::Leaf::new(InputLine::new(), theme())));
    group.add_child(0, Box::new(veld_core::leaf::Leaf::new(InputLine::new(), theme())));
    group.add_child(0, Box::new(veld_core::leaf::Leaf::new(InputLine::new(), theme())));
    group.add_child(0, Box::new(veld_core::leaf::Leaf::new(InputLine::new(), theme())));
    group.resize(Size::new(40, 10));
    group.select();

    // Start at 0 (top-left). Right → 1 (top-right)
    group.handle_event(&key(KeyCode::Right));
    assert_eq!(group.focused_idx(), 1);

    // Down → 3 (bottom-right)
    group.handle_event(&key(KeyCode::Down));
    assert_eq!(group.focused_idx(), 3);

    // Left → 2 (bottom-left)
    group.handle_event(&key(KeyCode::Left));
    assert_eq!(group.focused_idx(), 2);

    // Up → 0 (top-left)
    group.handle_event(&key(KeyCode::Up));
    assert_eq!(group.focused_idx(), 0);
}
