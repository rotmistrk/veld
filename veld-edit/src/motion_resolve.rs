//! Motion resolution — computes target cursor for a given motion.

use crate::buffer::TextBuffer;
use crate::cursor::Cursor;
use crate::motion::{Direction, Motion};

const PAGE: usize = 20;
const HALF_PAGE: usize = 10;

pub(crate) fn resolve(buf: &TextBuffer, cur: Cursor, motion: &Motion) -> Cursor {
    let (line, col, lc) = (cur.line(), cur.col(), buf.line_count());
    match motion {
        Motion::Left => {
            if col > 0 {
                Cursor::new(line, col - 1)
            } else if line > 0 {
                Cursor::new(line - 1, buf.line_len(line - 1))
            } else {
                cur
            }
        }
        Motion::Right => {
            if col < buf.line_len(line) {
                Cursor::new(line, col + 1)
            } else if line + 1 < lc {
                Cursor::new(line + 1, 0)
            } else {
                cur
            }
        }
        Motion::Up if line > 0 => Cursor::new(line - 1, col.min(buf.line_len(line - 1))),
        Motion::Down if line + 1 < lc => Cursor::new(line + 1, col.min(buf.line_len(line + 1))),
        Motion::Up | Motion::Down => cur,
        Motion::LineStart => Cursor::new(line, 0),
        Motion::LineEnd => Cursor::new(line, buf.line_len(line)),
        Motion::FirstNonBlank => {
            let c = buf
                .line(line)
                .unwrap_or("")
                .chars()
                .take_while(|c| c.is_whitespace())
                .count();
            Cursor::new(line, c)
        }
        Motion::FileStart => Cursor::new(0, 0),
        Motion::FileEnd => {
            let l = lc.saturating_sub(1);
            Cursor::new(l, buf.line_len(l))
        }
        Motion::PageUp => {
            let n = line.saturating_sub(PAGE);
            Cursor::new(n, col.min(buf.line_len(n)))
        }
        Motion::PageDown => {
            let n = (line + PAGE).min(lc - 1);
            Cursor::new(n, col.min(buf.line_len(n)))
        }
        Motion::HalfPageUp => {
            let n = line.saturating_sub(HALF_PAGE);
            Cursor::new(n, col.min(buf.line_len(n)))
        }
        Motion::HalfPageDown => {
            let n = (line + HALF_PAGE).min(lc - 1);
            Cursor::new(n, col.min(buf.line_len(n)))
        }
        Motion::WordForward => word_forward(buf, cur),
        Motion::WordBackward => word_backward(buf, cur),
        Motion::WordEnd => word_end(buf, cur),
        Motion::ParagraphForward => {
            for l in (line + 1)..lc {
                if buf.line(l).unwrap_or("").is_empty() {
                    return Cursor::new(l, 0);
                }
            }
            let l = lc.saturating_sub(1);
            Cursor::new(l, buf.line_len(l))
        }
        Motion::ParagraphBackward => {
            let mut l = line.saturating_sub(1);
            loop {
                if buf.line(l).unwrap_or("").is_empty() {
                    return Cursor::new(l, 0);
                }
                if l == 0 {
                    return Cursor::new(0, 0);
                }
                l -= 1;
            }
        }
        Motion::Line(n) => {
            let t = (*n).min(lc - 1);
            Cursor::new(t, col.min(buf.line_len(t)))
        }
        Motion::Column(n) => Cursor::new(line, (*n).min(buf.line_len(line))),
        Motion::Repeat(m, count) => (0..*count).fold(cur, |c, _| resolve(buf, c, m)),
        Motion::MatchingBracket => matching_bracket(buf, cur),
        Motion::FindChar(ch, d) => find_char(buf, cur, *ch, *d, false),
        Motion::TillChar(ch, d) => find_char(buf, cur, *ch, *d, true),
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn lchars(buf: &TextBuffer, line: usize) -> Vec<char> {
    buf.line(line).unwrap_or("").chars().collect()
}

fn word_forward(buf: &TextBuffer, cur: Cursor) -> Cursor {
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

fn word_backward(buf: &TextBuffer, cur: Cursor) -> Cursor {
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

fn word_end(buf: &TextBuffer, cur: Cursor) -> Cursor {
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

fn matching_bracket(buf: &TextBuffer, cur: Cursor) -> Cursor {
    let chars = lchars(buf, cur.line());
    if cur.col() >= chars.len() {
        return cur;
    }
    let ch = chars[cur.col()];
    let (target, fwd) = match ch {
        '(' => (')', true),
        '[' => (']', true),
        '{' => ('}', true),
        ')' => ('(', false),
        ']' => ('[', false),
        '}' => ('{', false),
        _ => return cur,
    };
    let mut depth: i32 = 1;
    let (mut l, mut c) = (cur.line(), cur.col());
    loop {
        if fwd {
            c += 1;
        } else if c > 0 {
            c -= 1;
        } else if l > 0 {
            l -= 1;
            c = buf.line_len(l);
            continue;
        } else {
            return cur;
        }
        let lc = lchars(buf, l);
        if c >= lc.len() {
            if fwd {
                l += 1;
                if l >= buf.line_count() {
                    return cur;
                }
                c = 0;
                continue;
            }
            return cur;
        }
        if lc[c] == ch {
            depth += 1;
        } else if lc[c] == target {
            depth -= 1;
            if depth == 0 {
                return Cursor::new(l, c);
            }
        }
    }
}

fn find_char(buf: &TextBuffer, cur: Cursor, ch: char, dir: Direction, till: bool) -> Cursor {
    let chars = lchars(buf, cur.line());
    match dir {
        Direction::Forward => {
            for (i, &c) in chars.iter().enumerate().skip(cur.col() + 1) {
                if c == ch {
                    return Cursor::new(
                        cur.line(),
                        if till {
                            i - 1
                        } else {
                            i
                        },
                    );
                }
            }
        }
        Direction::Backward => {
            for i in (0..cur.col()).rev() {
                if chars[i] == ch {
                    return Cursor::new(
                        cur.line(),
                        if till {
                            i + 1
                        } else {
                            i
                        },
                    );
                }
            }
        }
    }
    cur
}
