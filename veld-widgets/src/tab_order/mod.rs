//! Tab ordering strategies.

mod fixed_order;
mod lru_order;
mod tab_id;
mod traits;

pub use fixed_order::FixedOrder;
pub use lru_order::LruOrder;
pub use tab_id::TabId;
pub use traits::TabOrder;
