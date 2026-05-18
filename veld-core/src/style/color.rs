#![allow(non_upper_case_globals, non_snake_case)]
/// Terminal color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Color {
    #[default]
    Reset,
    Ansi(u8),
    Rgb(u8, u8, u8),
    /// Graphic-through: backend skips bg fill, graphic shows behind text.
    Transparent,
}

impl Color {
    pub const Black: Self = Self::Ansi(0);
    pub const Red: Self = Self::Ansi(1);
    pub const Green: Self = Self::Ansi(2);
    pub const Yellow: Self = Self::Ansi(3);
    pub const Blue: Self = Self::Ansi(4);
    pub const Magenta: Self = Self::Ansi(5);
    pub const Cyan: Self = Self::Ansi(6);
    pub const Gray: Self = Self::Ansi(7);
    pub const DarkGray: Self = Self::Ansi(8);
    pub const LightRed: Self = Self::Ansi(9);
    pub const LightGreen: Self = Self::Ansi(10);
    pub const LightYellow: Self = Self::Ansi(11);
    pub const LightBlue: Self = Self::Ansi(12);
    pub const LightMagenta: Self = Self::Ansi(13);
    pub const LightCyan: Self = Self::Ansi(14);
    pub const White: Self = Self::Ansi(15);

    /// 256-color indexed (0–255).
    pub const fn Indexed(n: u8) -> Self {
        Self::Ansi(n)
    }
}
