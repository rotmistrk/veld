//! Focus strategy — configurable focus navigation for groups.

mod container_focus;
mod linear_focus;
mod spatial_focus;
mod traits;

pub use container_focus::ContainerFocus;
pub use linear_focus::LinearFocus;
pub use spatial_focus::SpatialFocus;
pub use traits::FocusStrategy;
