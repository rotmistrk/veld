//! Word-motion helpers for cursor movement.

use crate::buffer::TextBuffer;
use crate::cursor::Cursor;

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub(crate) fn lchars(buf: &TextBuffer, line: usize) -> Vec<char> {
    buf.line(line).unwrap_or("").chars().collect()
}

pub(crate) fn word_forward(buf: &TextBuffer, cur: Cursor) -> Cursor {
    let lc = buf.line_count();
    let (mut l, mut c) = (cur.line(), cur.col());
    let chars = lchars(buf, l);
    while c < chars.len() && is_word(chars[c]) {
        c += 1;
    }
    while c < chars.len() && !is_word(chars[c]) {
        c += 1;
    }
    if c < chars.len() {
        return Cursor::new(l, c);
    }
    l += 1;
    while l < lc {
        let chars = lchars(buf, l);
        if let Some(p) = chars.iter().position(|ch| is_word(*ch)) {
            return Cursor::new(l, p);
        }
        l += 1;
    }
    let last = lc.saturating_sub(1);
    Cursor::new(last, buf.line_len(last))
}

pub(crate) fn word_backward(buf: &TextBuffer, cur: Cursor) -> Cursor {
    let (mut l, mut c) = (cur.line(), cur.col());
    if c == 0 {
        if l == 0 {
            return Cursor::new(0, 0);
        }
        l -= 1;
        c = buf.line_len(l);
    }
    let chars = lchars(buf, l);
    if c > 0 {
        c = c.saturating_sub(1);
    }
    while c > 0 && !is_word(chars[c]) {
        c -= 1;
    }
    while c > 0 && is_word(chars[c - 1]) {
        c -= 1;
    }
    Cursor::new(l, c)
}

pub(crate) fn word_end(buf: &TextBuffer, cur: Cursor) -> Cursor {
    let lc = buf.line_count();
    let (mut l, mut c) = (cur.line(), cur.col() + 1);
    let chars = lchars(buf, l);
    while c < chars.len() && !is_word(chars[c]) {
        c += 1;
    }
    while c < chars.len() && is_word(chars[c]) {
        c += 1;
    }
    if c > 0 && c <= chars.len() {
        return Cursor::new(l, c - 1);
    }
    l += 1;
    while l < lc {
        let chars = lchars(buf, l);
        if let Some(s) = chars.iter().position(|ch| is_word(*ch)) {
            let mut e = s;
            while e + 1 < chars.len() && is_word(chars[e + 1]) {
                e += 1;
            }
            return Cursor::new(l, e);
        }
        l += 1;
    }
    let last = lc.saturating_sub(1);
    Cursor::new(last, buf.line_len(last))
}
