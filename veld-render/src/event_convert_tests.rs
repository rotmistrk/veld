//! Tests for crossterm → veld event conversion.

use crossterm::event::{
    Event as CtEvent, KeyCode as CtKey, KeyEvent as CtKeyEvent, KeyEventKind, KeyEventState, KeyModifiers,
    MouseButton as CtButton, MouseEvent as CtMouseEvent, MouseEventKind,
};
use veld_core::event::{Event, KeyCode, MouseAction, MouseButton};

use crate::event_convert::convert_event;

fn ct_key(code: CtKey, mods: KeyModifiers) -> CtEvent {
    CtEvent::Key(CtKeyEvent {
        code,
        modifiers: mods,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    })
}

#[test]
fn char_key_no_modifiers() {
    let ev = convert_event(ct_key(CtKey::Char('a'), KeyModifiers::NONE));
    let Event::Key(k) = ev.unwrap() else {
        panic!()
    };
    assert_eq!(k.code(), KeyCode::Char('a'));
    assert!(!k.modifiers().ctrl());
    assert!(!k.modifiers().alt());
    assert!(!k.modifiers().shift());
}

#[test]
fn ctrl_c() {
    let ev = convert_event(ct_key(CtKey::Char('c'), KeyModifiers::CONTROL));
    let Event::Key(k) = ev.unwrap() else {
        panic!()
    };
    assert_eq!(k.code(), KeyCode::Char('c'));
    assert!(k.modifiers().ctrl());
}

#[test]
fn alt_shift_combo() {
    let mods = KeyModifiers::ALT | KeyModifiers::SHIFT;
    let ev = convert_event(ct_key(CtKey::Char('x'), mods));
    let Event::Key(k) = ev.unwrap() else {
        panic!()
    };
    assert!(k.modifiers().alt());
    assert!(k.modifiers().shift());
    assert!(!k.modifiers().ctrl());
}

#[test]
fn backtab() {
    let ev = convert_event(ct_key(CtKey::BackTab, KeyModifiers::SHIFT));
    let Event::Key(k) = ev.unwrap() else {
        panic!()
    };
    assert_eq!(k.code(), KeyCode::BackTab);
}

#[test]
fn function_keys() {
    let ev = convert_event(ct_key(CtKey::F(5), KeyModifiers::NONE));
    let Event::Key(k) = ev.unwrap() else {
        panic!()
    };
    assert_eq!(k.code(), KeyCode::F(5));
}

#[test]
fn nav_keys() {
    for (ct, veld) in [
        (CtKey::Up, KeyCode::Up),
        (CtKey::Down, KeyCode::Down),
        (CtKey::Left, KeyCode::Left),
        (CtKey::Right, KeyCode::Right),
        (CtKey::Home, KeyCode::Home),
        (CtKey::End, KeyCode::End),
        (CtKey::PageUp, KeyCode::PageUp),
        (CtKey::PageDown, KeyCode::PageDown),
        (CtKey::Insert, KeyCode::Insert),
        (CtKey::Delete, KeyCode::Delete),
        (CtKey::Enter, KeyCode::Enter),
        (CtKey::Esc, KeyCode::Esc),
        (CtKey::Tab, KeyCode::Tab),
        (CtKey::Backspace, KeyCode::Backspace),
    ] {
        let ev = convert_event(ct_key(ct, KeyModifiers::NONE));
        let Event::Key(k) = ev.unwrap() else {
            panic!("expected Key for {ct:?}")
        };
        assert_eq!(k.code(), veld, "mismatch for {ct:?}");
    }
}

#[test]
fn unsupported_key_returns_none() {
    let ev = convert_event(ct_key(CtKey::Null, KeyModifiers::NONE));
    assert!(ev.is_none());
}

#[test]
fn mouse_press() {
    let m = CtMouseEvent {
        kind: MouseEventKind::Down(CtButton::Left),
        column: 10,
        row: 5,
        modifiers: KeyModifiers::NONE,
    };
    let ev = convert_event(CtEvent::Mouse(m));
    let Event::Mouse(me) = ev.unwrap() else {
        panic!()
    };
    assert_eq!(me.action(), MouseAction::Press);
    assert_eq!(me.button(), MouseButton::Left);
    assert_eq!(me.x(), 10);
    assert_eq!(me.y(), 5);
}

#[test]
fn mouse_scroll() {
    let m = CtMouseEvent {
        kind: MouseEventKind::ScrollUp,
        column: 0,
        row: 0,
        modifiers: KeyModifiers::NONE,
    };
    let ev = convert_event(CtEvent::Mouse(m));
    let Event::Mouse(me) = ev.unwrap() else {
        panic!()
    };
    assert_eq!(me.action(), MouseAction::ScrollUp);
    assert_eq!(me.button(), MouseButton::None);
}

#[test]
fn mouse_right_button() {
    let m = CtMouseEvent {
        kind: MouseEventKind::Down(CtButton::Right),
        column: 3,
        row: 7,
        modifiers: KeyModifiers::CONTROL,
    };
    let ev = convert_event(CtEvent::Mouse(m));
    let Event::Mouse(me) = ev.unwrap() else {
        panic!()
    };
    assert_eq!(me.button(), MouseButton::Right);
    assert!(me.modifiers().ctrl());
}

#[test]
fn resize_event() {
    let ev = convert_event(CtEvent::Resize(120, 40)).unwrap();
    if let Event::Resize(w, h) = ev {
        assert_eq!(w, 120);
        assert_eq!(h, 40);
    } else {
        panic!("expected Resize");
    }
}

#[test]
fn focus_events() {
    let gained = convert_event(CtEvent::FocusGained).unwrap();
    assert!(matches!(gained, Event::FocusIn));
    let lost = convert_event(CtEvent::FocusLost).unwrap();
    assert!(matches!(lost, Event::FocusOut));
}

#[test]
fn paste_returns_none() {
    let ev = convert_event(CtEvent::Paste("hello".into()));
    assert!(ev.is_none());
}
