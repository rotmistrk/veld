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
