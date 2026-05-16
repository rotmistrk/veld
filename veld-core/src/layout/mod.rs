//! Layout trait and types — first-class geometry for groups.

mod fixed_layout;
mod gravity;
mod layout_result;
mod line_segment;
mod orientation;
mod pack_layout;
mod pack_side;
mod size_hint;
mod slot_geometry;
mod stack_layout;
mod stretch;
mod traits;

pub use fixed_layout::FixedLayout;
pub use gravity::Gravity;
pub use layout_result::LayoutResult;
pub use line_segment::LineSegment;
pub use orientation::Orientation;
pub use pack_layout::PackLayout;
pub use pack_side::PackSide;
pub use size_hint::SizeHint;
pub use slot_geometry::SlotGeometry;
pub use stack_layout::StackLayout;
pub use stretch::Stretch;
pub use traits::Layout;
