//! Integration tests for Completable trait on InputLine.

use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, KeyMod};
use veld_core::leaf::LeafContent;
use veld_widgets::{Completable, Completer, Completion, InputLine};

/// Test completer that returns fixed completions based on prefix matching.
struct TestCompleter {
    candidates: Vec<(String, usize, usize)>,
}

impl TestCompleter {
    fn prefix(words: &[&str]) -> Self {
        Self {
            candidates: words.iter().map(|w| (w.to_string(), 0, 0)).collect(),
        }
    }

    fn with_ranges(candidates: Vec<(&str, usize, usize)>) -> Self {
        Self {
            candidates: candidates.into_iter().map(|(t, s, e)| (t.to_string(), s, e)).collect(),
        }
    }
}

impl Completer for TestCompleter {
    fn complete(&self, input: &str, cursor: usize) -> Vec<Completion> {
        let before = &input[..cursor];
        let token_start = before.rfind(' ').map_or(0, |i| i + 1);
        let prefix = &before[token_start..];
        self.candidates
            .iter()
            .filter(|(text, _, _)| text.starts_with(prefix))
            .map(|(text, s, e)| {
                let start = if *s == 0 && *e == 0 {
                    token_start
                } else {
                    *s
                };
                let end = if *s == 0 && *e == 0 {
                    cursor
                } else {
                    *e
                };
                Completion::new(text, start, end)
            })
            .collect()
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
    assert_eq!(input.completions().len(), 2);
    assert_eq!(input.completions()[0].text(), "hello");
    assert_eq!(input.completions()[1].text(), "help");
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

    // Wrap around
    let _ = input.handle_event(&key(KeyCode::Tab));
    assert_eq!(input.selected_completion(), Some(0));

    // Prev wraps back
    let _ = input.handle_event(&shift_key(KeyCode::Tab));
    assert_eq!(input.selected_completion(), Some(2));
}

#[test]
fn accept_replaces_token() {
    let completer = TestCompleter::prefix(&["commit", "checkout"]);
    let mut input = InputLine::new().with_completer(Box::new(completer));
    type_str(&mut input, "git com");
    let _ = input.handle_event(&key(KeyCode::Tab));
    assert_eq!(input.completions()[0].text(), "commit");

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
    assert_eq!(input.text(), "hel");
}

#[test]
fn no_completer_tab_consumed() {
    let mut input = InputLine::new();
    type_str(&mut input, "hello");
    let result = input.handle_event(&key(KeyCode::Tab));
    assert_eq!(result, HandleResult::Consumed);
    assert!(!input.is_completing());
}

#[test]
fn replace_range_mid_line() {
    // "aws s3 cp s3://bu" — token "s3://bu" starts at byte 10, ends at 17
    let completer = TestCompleter::with_ranges(vec![("s3://bucket/", 10, 17)]);
    let mut input = InputLine::new().with_completer(Box::new(completer));
    type_str(&mut input, "aws s3 cp s3://bu");
    let _ = input.handle_event(&key(KeyCode::Tab));
    assert!(input.is_completing());

    let _ = input.handle_event(&key(KeyCode::Enter));
    assert_eq!(input.text(), "aws s3 cp s3://bucket/");
    assert_eq!(input.cursor(), 22);
}

#[test]
fn empty_completions() {
    let completer = TestCompleter::prefix(&["xyz"]);
    let mut input = InputLine::new().with_completer(Box::new(completer));
    type_str(&mut input, "abc");
    let _ = input.handle_event(&key(KeyCode::Tab));
    assert!(!input.is_completing());
    assert_eq!(input.selected_completion(), None);
}
