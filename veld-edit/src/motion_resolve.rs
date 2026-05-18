//! Motion resolution — computes target cursor for a given motion.

use crate::buffer::TextBuffer;
use crate::cursor::Cursor;
use crate::motion::{Direction, Motion};
use crate::word_motion::{lchars, word_backward, word_end, word_forward};

const PAGE: usize = 20;
const HALF_PAGE: usize = 10;

pub(crate) fn resolve(buf: &TextBuffer, cur: Cursor, motion: &Motion) -> Cursor {
    let (line, col, lc) = (cur.line(), cur.col(), buf.line_count());
    match motion {
        Motion::Left => resolve_left(buf, line, col),
        Motion::Right => resolve_right(buf, line, col, lc),
        Motion::Up if line > 0 => Cursor::new(line - 1, col.min(buf.line_len(line - 1))),
        Motion::Down if line + 1 < lc => Cursor::new(line + 1, col.min(buf.line_len(line + 1))),
        Motion::Up | Motion::Down => cur,
        Motion::LineStart => Cursor::new(line, 0),
        Motion::LineEnd => Cursor::new(line, buf.line_len(line)),
        Motion::FirstNonBlank => resolve_first_non_blank(buf, line),
        Motion::FileStart => Cursor::new(0, 0),
        Motion::FileEnd => {
            let l = lc.saturating_sub(1);
            Cursor::new(l, buf.line_len(l))
        }
        Motion::PageUp => resolve_vertical(buf, line, col, lc, PAGE, false),
        Motion::PageDown => resolve_vertical(buf, line, col, lc, PAGE, true),
        Motion::HalfPageUp => resolve_vertical(buf, line, col, lc, HALF_PAGE, false),
        Motion::HalfPageDown => resolve_vertical(buf, line, col, lc, HALF_PAGE, true),
        Motion::WordForward => word_forward(buf, cur),
        Motion::WordBackward => word_backward(buf, cur),
        Motion::WordEnd => word_end(buf, cur),
        Motion::ParagraphForward => resolve_paragraph_forward(buf, line, lc),
        Motion::ParagraphBackward => resolve_paragraph_backward(buf, line),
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

fn resolve_left(buf: &TextBuffer, line: usize, col: usize) -> Cursor {
    if col > 0 {
        Cursor::new(line, col - 1)
    } else if line > 0 {
        Cursor::new(line - 1, buf.line_len(line - 1))
    } else {
        Cursor::new(line, col)
    }
}

fn resolve_right(buf: &TextBuffer, line: usize, col: usize, lc: usize) -> Cursor {
    if col < buf.line_len(line) {
        Cursor::new(line, col + 1)
    } else if line + 1 < lc {
        Cursor::new(line + 1, 0)
    } else {
        Cursor::new(line, col)
    }
}

fn resolve_first_non_blank(buf: &TextBuffer, line: usize) -> Cursor {
    let c = buf
        .line(line)
        .unwrap_or("")
        .chars()
        .take_while(|c| c.is_whitespace())
        .count();
    Cursor::new(line, c)
}

fn resolve_vertical(buf: &TextBuffer, line: usize, col: usize, lc: usize, amount: usize, down: bool) -> Cursor {
    let n = if down {
        (line + amount).min(lc - 1)
    } else {
        line.saturating_sub(amount)
    };
    Cursor::new(n, col.min(buf.line_len(n)))
}

fn resolve_paragraph_forward(buf: &TextBuffer, line: usize, lc: usize) -> Cursor {
    for l in (line + 1)..lc {
        if buf.line(l).unwrap_or("").is_empty() {
            return Cursor::new(l, 0);
        }
    }
    let l = lc.saturating_sub(1);
    Cursor::new(l, buf.line_len(l))
}

fn resolve_paragraph_backward(buf: &TextBuffer, line: usize) -> Cursor {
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

fn find_bracket_pair(ch: char) -> Option<(char, bool)> {
    match ch {
        '(' => Some((')', true)),
        '[' => Some((']', true)),
        '{' => Some(('}', true)),
        ')' => Some(('(', false)),
        ']' => Some(('[', false)),
        '}' => Some(('{', false)),
        _ => None,
    }
}

fn matching_bracket(buf: &TextBuffer, cur: Cursor) -> Cursor {
    let chars = lchars(buf, cur.line());
    if cur.col() >= chars.len() {
        return cur;
    }
    let ch = chars[cur.col()];
    let (target, fwd) = match find_bracket_pair(ch) {
        Some(pair) => pair,
        None => return cur,
    };
    scan_for_match(buf, cur, ch, target, fwd)
}

fn scan_for_match(buf: &TextBuffer, cur: Cursor, open: char, close: char, fwd: bool) -> Cursor {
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
        if lc[c] == open {
            depth += 1;
        } else if lc[c] == close {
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
