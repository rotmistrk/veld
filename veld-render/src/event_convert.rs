//! Crossterm event → veld event conversion.

use crossterm::event::{
    Event as CtEvent, KeyCode as CtKey, KeyModifiers, MouseButton as CtButton, MouseEventKind as CtMouseKind,
};
use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod, MouseAction, MouseButton, MouseEvent};
use veld_core::geometry::Point;

/// Convert a crossterm event to a veld event. Returns None for unsupported events.
pub(crate) fn convert_event(ct: CtEvent) -> Option<Event> {
    match ct {
        CtEvent::Key(k) => convert_key(k),
        CtEvent::Mouse(m) => convert_mouse(m),
        CtEvent::Resize(w, h) => Some(Event::Resize(w, h)),
        CtEvent::FocusGained => Some(Event::FocusIn),
        CtEvent::FocusLost => Some(Event::FocusOut),
        CtEvent::Paste(_) => None,
    }
}

fn convert_key(k: crossterm::event::KeyEvent) -> Option<Event> {
    let code = match k.code {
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
        CtKey::Insert => KeyCode::Insert,
        CtKey::F(n) => KeyCode::F(n),
        _ => return None,
    };
    let mods = convert_modifiers(k.modifiers);
    Some(Event::Key(KeyEvent::new(code, mods)))
}

fn convert_mouse(m: crossterm::event::MouseEvent) -> Option<Event> {
    let (action, button) = match m.kind {
        CtMouseKind::Down(b) => (MouseAction::Press, convert_button(b)),
        CtMouseKind::Up(b) => (MouseAction::Release, convert_button(b)),
        CtMouseKind::Drag(b) => (MouseAction::Move, convert_button(b)),
        CtMouseKind::Moved => (MouseAction::Move, MouseButton::None),
        CtMouseKind::ScrollUp => (MouseAction::ScrollUp, MouseButton::None),
        CtMouseKind::ScrollDown => (MouseAction::ScrollDown, MouseButton::None),
        _ => return None,
    };
    let mods = convert_modifiers(m.modifiers);
    Some(Event::Mouse(MouseEvent::new(
        action,
        button,
        Point::new(m.column, m.row),
        Point::new(m.column, m.row),
        None,
        None,
        mods,
    )))
}

fn convert_button(b: CtButton) -> MouseButton {
    match b {
        CtButton::Left => MouseButton::Left,
        CtButton::Right => MouseButton::Right,
        CtButton::Middle => MouseButton::Middle,
    }
}

fn convert_modifiers(m: KeyModifiers) -> KeyMod {
    KeyMod::new(
        m.contains(KeyModifiers::CONTROL),
        m.contains(KeyModifiers::ALT),
        m.contains(KeyModifiers::SHIFT),
    )
}
