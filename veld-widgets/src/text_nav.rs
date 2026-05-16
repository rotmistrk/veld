//! Word and char boundary helpers for text navigation.

pub fn prev_char_boundary(text: &str, pos: usize) -> usize {
    let mut p = pos.saturating_sub(1);
    while p > 0 && !text.is_char_boundary(p) {
        p -= 1;
    }
    p
}

pub fn next_char_boundary(text: &str, pos: usize) -> usize {
    let mut p = pos + 1;
    while p < text.len() && !text.is_char_boundary(p) {
        p += 1;
    }
    p.min(text.len())
}

pub fn prev_word_boundary(text: &str, cursor: usize) -> usize {
    let mut pos = cursor;
    // Skip non-alnum backwards
    while pos > 0 {
        let prev = prev_char_boundary(text, pos);
        if text[prev..pos].chars().next().is_some_and(|c| c.is_alphanumeric()) {
            break;
        }
        pos = prev;
    }
    // Skip alnum backwards
    while pos > 0 {
        let prev = prev_char_boundary(text, pos);
        if !text[prev..pos].chars().next().is_some_and(|c| c.is_alphanumeric()) {
            break;
        }
        pos = prev;
    }
    pos
}

pub fn next_word_boundary(text: &str, cursor: usize) -> usize {
    let len = text.len();
    let mut pos = cursor;
    // Skip alnum forwards
    while pos < len {
        let next = next_char_boundary(text, pos);
        if !text[pos..next].chars().next().is_some_and(|c| c.is_alphanumeric()) {
            break;
        }
        pos = next;
    }
    // Skip non-alnum forwards
    while pos < len {
        let next = next_char_boundary(text, pos);
        if text[pos..next].chars().next().is_some_and(|c| c.is_alphanumeric()) {
            break;
        }
        pos = next;
    }
    pos
}
