//! Integration tests for Navigable trait on InputLine.

use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, KeyMod};
use veld_core::leaf::LeafContent;
use veld_widgets::{History, InputLine, MemoryHistory, Navigable};

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn type_str(input: &mut InputLine, s: &str) {
    for ch in s.chars() {
        let _ = input.handle_event(&key(KeyCode::Char(ch)));
    }
}

#[test]
fn history_push_and_entries() {
    let mut h = MemoryHistory::new(100);
    h.push("first".into());
    h.push("second".into());
    h.push("third".into());
    assert_eq!(h.entries(), &["first", "second", "third"]);
}

#[test]
fn history_deduplicates() {
    let mut h = MemoryHistory::new(100);
    h.push("hello".into());
    h.push("world".into());
    h.push("hello".into());
    assert_eq!(h.entries(), &["world", "hello"]);
}

#[test]
fn history_max_size() {
    let mut h = MemoryHistory::new(3);
    h.push("a".into());
    h.push("b".into());
    h.push("c".into());
    h.push("d".into());
    assert_eq!(h.entries(), &["b", "c", "d"]);
    assert_eq!(h.len(), 3);
}

#[test]
fn history_search_prefix() {
    let mut h = MemoryHistory::new(100);
    h.push("apple".into());
    h.push("banana".into());
    h.push("apricot".into());
    let results = h.search("ap");
    assert_eq!(results, vec!["apricot", "apple"]);
    assert!(h.search("xyz").is_empty());
}

#[test]
fn navigate_up_shows_previous() {
    let mut input = InputLine::new().with_history(Box::new(MemoryHistory::new(100)));
    type_str(&mut input, "a");
    input.commit_to_history();
    input.set_text("");
    type_str(&mut input, "b");
    input.commit_to_history();
    input.set_text("");
    type_str(&mut input, "c");

    let _ = input.handle_event(&key(KeyCode::Up));
    assert_eq!(input.text(), "b");

    let _ = input.handle_event(&key(KeyCode::Up));
    assert_eq!(input.text(), "a");
}

#[test]
fn navigate_down_restores() {
    let mut input = InputLine::new().with_history(Box::new(MemoryHistory::new(100)));
    type_str(&mut input, "a");
    input.commit_to_history();
    input.set_text("");
    type_str(&mut input, "b");
    input.commit_to_history();
    input.set_text("");
    type_str(&mut input, "c");

    let _ = input.handle_event(&key(KeyCode::Up));
    let _ = input.handle_event(&key(KeyCode::Up));
    assert_eq!(input.text(), "a");

    let _ = input.handle_event(&key(KeyCode::Down));
    assert_eq!(input.text(), "b");

    let _ = input.handle_event(&key(KeyCode::Down));
    assert_eq!(input.text(), "c");
    assert!(!input.is_navigating());
}

#[test]
fn cancel_navigation_restores_text() {
    let mut input = InputLine::new().with_history(Box::new(MemoryHistory::new(100)));
    type_str(&mut input, "old");
    input.commit_to_history();
    input.set_text("");
    type_str(&mut input, "new");

    let _ = input.handle_event(&key(KeyCode::Up));
    assert_eq!(input.text(), "old");

    let _ = input.handle_event(&key(KeyCode::Esc));
    assert_eq!(input.text(), "new");
    assert!(!input.is_navigating());
}

#[test]
fn no_history_ignores_up_down() {
    let mut input = InputLine::new();
    type_str(&mut input, "hello");
    let result = input.handle_event(&key(KeyCode::Up));
    assert_eq!(result, HandleResult::Ignored);
    let result = input.handle_event(&key(KeyCode::Down));
    assert_eq!(result, HandleResult::Ignored);
    assert_eq!(input.text(), "hello");
}

#[test]
fn commit_adds_to_history() {
    let mut input = InputLine::new().with_history(Box::new(MemoryHistory::new(100)));
    type_str(&mut input, "hello");
    input.commit_to_history();
    let h = input.history().expect("history attached");
    assert_eq!(h.entries(), &["hello"]);
}
