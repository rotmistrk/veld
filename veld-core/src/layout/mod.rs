//! Layout trait and types — first-class geometry for groups.

mod layout_result;
mod line_segment;
mod orientation;
mod size_hint;
mod slot_geometry;
mod stretch;
mod traits;

pub use layout_result::LayoutResult;
pub use line_segment::LineSegment;
pub use orientation::Orientation;
pub use size_hint::SizeHint;
pub use slot_geometry::SlotGeometry;
pub use stretch::Stretch;
pub use traits::Layout;
