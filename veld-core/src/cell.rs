//! Cell — single character cell in a buffer.

use crate::style::StyleId;

// Re-exports for TXV compat: `use veld_core::cell::{Color, Style, Attrs}`
pub use crate::style::{Attrs, Color, ResolvedStyle as Style};

/// A single cell in the buffer. Carries semantic style, not resolved colors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    ch: char,
    style: StyleId,
    /// Display width: 1=normal, 2=wide primary, 0=wide continuation, 255=transparent.
    width: u8,
}

impl Cell {
    pub fn new(ch: char, style: StyleId, width: u8) -> Self {
        Self { ch, style, width }
    }

    pub fn ch(&self) -> char {
        self.ch
    }

    pub fn style(&self) -> StyleId {
        self.style
    }

    pub fn width(&self) -> u8 {
        self.width
    }

    pub fn blank() -> Self {
        Self {
            ch: ' ',
            style: StyleId::DEFAULT,
            width: 1,
        }
    }

    /// Transparent cell — skipped during compositing (parent shows through).
    pub fn transparent() -> Self {
        Self {
            ch: '\0',
            style: StyleId::DEFAULT,
            width: u8::MAX,
        }
    }

    /// Whether this cell is skipped during blit (view-through transparency).
    pub fn is_transparent(&self) -> bool {
        self.width == u8::MAX
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self::blank()
    }
}
