//! Wrap layout — logical↔physical coordinate mapping.

mod char_wrap;
mod no_wrap;
pub mod traits;
mod word_wrap;

#[cfg(test)]
mod tests;

pub use char_wrap::CharWrapLayout;
pub use no_wrap::NoWrapLayout;
pub use traits::{WrapAlign, WrapLayout, WrapStrategy};
pub use word_wrap::WordWrapLayout;
