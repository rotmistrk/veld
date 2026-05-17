//! Integration tests for InlineEditable on ListView.

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::leaf::LeafContent;
use veld_widgets::{InlineEditable, ListView, StringItems};

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn char_key(c: char) -> Event {
    Event::Key(KeyEvent::new(KeyCode::Char(c), KeyMod::default()))
}

fn make_list() -> ListView {
    let items = vec!["alpha".into(), "beta".into(), "gamma".into()];
    let mut lv = ListView::new(Box::new(StringItems::new(items)));
    lv.set_height(5);
    lv
}

#[test]
fn begin_edit_activates_editor() {
    let mut lv = make_list();
    lv.set_selected(1);
    let _ = lv.handle_event(&key(KeyCode::Enter));
    assert!(lv.is_editing());
    assert_eq!(lv.editing_index(), Some(1));
    assert_eq!(lv.edit_value(), Some("beta"));
}

#[test]
fn typing_in_editor() {
    let mut lv = make_list();
    let _ = lv.handle_event(&key(KeyCode::Enter));
    let _ = lv.handle_event(&char_key('X'));
    // Editor text is original + typed char (cursor was at end)
    assert_eq!(lv.edit_value(), Some("alphaX"));
}

#[test]
fn commit_updates_item() {
    let mut lv = make_list();
    lv.set_selected(0);
    let _ = lv.handle_event(&key(KeyCode::Enter));
    // Clear and type new text
    let _ = lv.handle_event(&key(KeyCode::Home));
    // Select all via Ctrl+A not available easily, just append
    let _ = lv.handle_event(&key(KeyCode::End));
    let _ = lv.handle_event(&char_key('!'));
    let _ = lv.handle_event(&key(KeyCode::Enter)); // commit
    assert!(!lv.is_editing());
    assert_eq!(lv.items().render_item(0), "alpha!");
}

#[test]
fn cancel_preserves_item() {
    let mut lv = make_list();
    lv.set_selected(2);
    let _ = lv.handle_event(&key(KeyCode::Enter));
    let _ = lv.handle_event(&char_key('Z'));
    let _ = lv.handle_event(&key(KeyCode::Esc)); // cancel
    assert!(!lv.is_editing());
    assert_eq!(lv.items().render_item(2), "gamma");
}

#[test]
fn editor_receives_keys() {
    let mut lv = make_list();
    lv.set_selected(1);
    let _ = lv.handle_event(&key(KeyCode::Enter));
    let _ = lv.handle_event(&char_key('a'));
    let _ = lv.handle_event(&char_key('b'));
    let _ = lv.handle_event(&char_key('c'));
    let _ = lv.handle_event(&key(KeyCode::Backspace));
    assert_eq!(lv.edit_value(), Some("betaab"));
}

#[test]
fn nav_keys_blocked_during_edit() {
    let mut lv = make_list();
    lv.set_selected(1);
    let _ = lv.handle_event(&key(KeyCode::Enter));
    assert_eq!(lv.editing_index(), Some(1));
    let _ = lv.handle_event(&key(KeyCode::Down));
    // Still editing same index — Down went to editor, not list nav
    assert!(lv.is_editing());
    assert_eq!(lv.editing_index(), Some(1));
    assert_eq!(lv.selected(), 1);
}
