/// System color mode — detected by backend or configured by user.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorMode {
    #[default]
    Dark,
    Light,
}
