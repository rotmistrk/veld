/// Box-drawing characters for a line style.
#[derive(Clone, Copy, Debug)]
pub struct LineChars {
    h: char,
    v: char,
    tl: char,
    tr: char,
    bl: char,
    br: char,
    t_down: char,
    t_up: char,
    t_right: char,
    t_left: char,
    cross: char,
}

impl LineChars {
    /// Create from individual line/corner/junction characters.
    /// `lines`: [horizontal, vertical]
    /// `corners`: [top-left, top-right, bottom-left, bottom-right]
    /// `junctions`: [t-down, t-up, t-right, t-left, cross]
    pub const fn new(lines: [char; 2], corners: [char; 4], junctions: [char; 5]) -> Self {
        Self {
            h: lines[0],
            v: lines[1],
            tl: corners[0],
            tr: corners[1],
            bl: corners[2],
            br: corners[3],
            t_down: junctions[0],
            t_up: junctions[1],
            t_right: junctions[2],
            t_left: junctions[3],
            cross: junctions[4],
        }
    }

    pub fn h(&self) -> char {
        self.h
    }
    pub fn v(&self) -> char {
        self.v
    }
    pub fn tl(&self) -> char {
        self.tl
    }
    pub fn tr(&self) -> char {
        self.tr
    }
    pub fn bl(&self) -> char {
        self.bl
    }
    pub fn br(&self) -> char {
        self.br
    }
    pub fn t_down(&self) -> char {
        self.t_down
    }
    pub fn t_up(&self) -> char {
        self.t_up
    }
    pub fn t_right(&self) -> char {
        self.t_right
    }
    pub fn t_left(&self) -> char {
        self.t_left
    }
    pub fn cross(&self) -> char {
        self.cross
    }

    pub const ASCII: Self = Self::new(['-', '|'], ['+', '+', '+', '+'], ['+', '+', '+', '+', '+']);

    pub const THIN: Self = Self::new(['─', '│'], ['┌', '┐', '└', '┘'], ['┬', '┴', '├', '┤', '┼']);

    pub const DOUBLE: Self = Self::new(['═', '║'], ['╔', '╗', '╚', '╝'], ['╦', '╩', '╠', '╣', '╬']);

    pub const ROUNDED: Self = Self::new(['─', '│'], ['╭', '╮', '╰', '╯'], ['┬', '┴', '├', '┤', '┼']);
}
