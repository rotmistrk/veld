//! Geometry primitives — each type in its own module for strict encapsulation.

mod point;
mod rect;
mod size;

pub use point::Point;
pub use rect::{rect_subtract, Rect};
pub use size::Size;
