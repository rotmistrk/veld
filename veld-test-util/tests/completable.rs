//! Integration tests for Completable trait on InputLine.

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::leaf::LeafContent;
use veld_widgets::{Completable, Completer, CompletionVisitor, InputLine};

/// Test completer that returns fixed completions based on prefix matching.
struct TestCompleter {
    candidates: Vec<String>,
}

impl TestCompleter {
    fn prefix(words: &[&str]) -> Self {
        Self {
            candidates: words.iter().map(|w| w.to_string()).collect(),
        }
    }
}

impl Completer for TestCompleter {
    fn complete(&self, input: &str, cursor: usize, visitor: &mut dyn CompletionVisitor) {
        let before = &input[..cursor];
        let token_start = before.rfind(' ').map_or(0, |i| i + 1);
        let prefix = &before[token_start..];
        for text in &self.candidates {
            if text.starts_with(prefix) {
                visitor.visit(text, text, None, token_start, cursor);
            }
        }
    }
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::default()))
}

fn shift_key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyMod::new(false, false, true)))
}

fn type_str(input: &mut InputLine, s: &str) {
    for ch in s.chars() {
        let _ = input.handle_event(&key(KeyCode::Char(ch)));
    }
}

#[test]
fn complete_triggers_completer() {
    let completer = TestCompleter::prefix(&["hello", "help", "world"]);
    let mut input = InputLine::new().with_completer(Box::new(completer));
    type_str(&mut input, "he");
    let _ = input.handle_event(&key(KeyCode::Tab));
    assert!(input.is_completing());
    assert_eq!(input.completion_count(), 2);
    assert_eq!(input.completion_display(0), "hello");
    assert_eq!(input.completion_display(1), "help");
}

#[test]
fn next_prev_cycles() {
    let completer = TestCompleter::prefix(&["aaa", "aab", "aac"]);
    let mut input = InputLine::new().with_completer(Box::new(completer));
    type_str(&mut input, "aa");
    let _ = input.handle_event(&key(KeyCode::Tab));
    assert_eq!(input.selected_completion(), Some(0));

    let _ = input.handle_event(&key(KeyCode::Tab));
    assert_eq!(input.selected_completion(), Some(1));

    let _ = input.handle_event(&key(KeyCode::Tab));
    assert_eq!(input.selected_completion(), Some(2));

    let _ = input.handle_event(&key(KeyCode::Tab));
    assert_eq!(input.selected_completion(), Some(0));

    let _ = input.handle_event(&shift_key(KeyCode::Tab));
    assert_eq!(input.selected_completion(), Some(2));
}

#[test]
fn accept_replaces_token() {
    let completer = TestCompleter::prefix(&["commit", "checkout"]);
    let mut input = InputLine::new().with_completer(Box::new(completer));
    type_str(&mut input, "git com");
    let _ = input.handle_event(&key(KeyCode::Tab));
    assert_eq!(input.completion_display(0), "commit");

    let _ = input.handle_event(&key(KeyCode::Enter));
    assert_eq!(input.text(), "git commit");
    assert!(!input.is_completing());
}

#[test]
fn dismiss_clears() {
    let completer = TestCompleter::prefix(&["hello", "help"]);
    let mut input = InputLine::new().with_completer(Box::new(completer));
    type_str(&mut input, "he");
    let _ = input.handle_event(&key(KeyCode::Tab));
    assert!(input.is_completing());

    let _ = input.handle_event(&key(KeyCode::Esc));
    assert!(!input.is_completing());
    assert_eq!(input.selected_completion(), None);
}

#[test]
fn typing_dismisses_completions() {
    let completer = TestCompleter::prefix(&["hello", "help"]);
    let mut input = InputLine::new().with_completer(Box::new(completer));
    type_str(&mut input, "he");
    let _ = input.handle_event(&key(KeyCode::Tab));
    assert!(input.is_completing());

    let _ = input.handle_event(&key(KeyCode::Char('l')));
    assert!(!input.is_completing());
}
