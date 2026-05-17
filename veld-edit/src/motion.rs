//! Motion — the universal movement primitive.

/// Direction for search/find operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Backward,
}

/// A cursor motion. Keymaps translate keys into these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    WordForward,
    WordBackward,
    WordEnd,
    LineStart,
    LineEnd,
    FirstNonBlank,
    FileStart,
    FileEnd,
    PageUp,
    PageDown,
    HalfPageUp,
    HalfPageDown,
    ParagraphForward,
    ParagraphBackward,
    MatchingBracket,
    FindChar(char, Direction),
    TillChar(char, Direction),
    Line(usize),
    Column(usize),
    Repeat(Box<Motion>, usize),
}
