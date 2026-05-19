//! Event types and dispatch infrastructure.

mod event_collector;
mod group_parent_handle;
mod handle_result;
mod key_code;
mod key_event;
mod key_mod;
mod mouse_action;
mod mouse_button;
mod mouse_event;
mod parent_handle;
mod types;
mod view_id;
mod view_options;

pub use handle_result::HandleResult;
pub use key_code::KeyCode;
pub use key_event::KeyEvent;
pub use key_mod::KeyMod;
pub use mouse_action::MouseAction;
pub use mouse_button::MouseButton;
pub use mouse_event::MouseEvent;
pub use parent_handle::ParentHandle;
pub use types::Event;
pub use view_id::ViewId;
pub use view_options::ViewOptions;

pub(crate) use event_collector::EventCollector;
pub(crate) use group_parent_handle::GroupParentHandle;

/// Command identifier.
pub type CommandId = u16;
