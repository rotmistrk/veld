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
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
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
    ) -> Self {
        Self {
            h,
            v,
            tl,
            tr,
            bl,
            br,
            t_down,
            t_up,
            t_right,
            t_left,
            cross,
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

    pub const ASCII: Self = Self::new('-', '|', '+', '+', '+', '+', '+', '+', '+', '+', '+');

    pub const THIN: Self = Self::new('─', '│', '┌', '┐', '└', '┘', '┬', '┴', '├', '┤', '┼');

    pub const DOUBLE: Self = Self::new('═', '║', '╔', '╗', '╚', '╝', '╦', '╩', '╠', '╣', '╬');

    pub const ROUNDED: Self = Self::new('─', '│', '╭', '╮', '╰', '╯', '┬', '┴', '├', '┤', '┼');
}
