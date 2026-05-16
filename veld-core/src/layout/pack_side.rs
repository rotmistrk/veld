/// Side from which a child peels space in a PackLayout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackSide {
    Left,
    Right,
    Top,
    Bottom,
    Fill,
}
