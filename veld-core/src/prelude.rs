//! Prelude — convenience re-exports for application code.
//!
//! Migration bridge: provides a familiar import surface for code
//! transitioning from TXV to Veld.

pub use crate::buffer::Buffer;
pub use crate::cell::Cell;
pub use crate::close_result::CloseResult;
pub use crate::completer::Completer;
pub use crate::completion::Completion;
pub use crate::event::{
    Event, HandleResult, KeyCode, KeyEvent, KeyMod, MouseAction, MouseButton, MouseEvent, ParentHandle, ViewId,
    ViewOptions,
};
pub use crate::event_sink::EventSink;
pub use crate::geometry::{Point, Rect, Size};
pub use crate::group_state::GroupState;
pub use crate::layout::SizeHint;
pub use crate::message::Message;
pub use crate::msg_level::MsgLevel;
pub use crate::style::{Attrs, Color, ResolvedStyle as Style, StyleId};
pub use crate::view::View;
pub use crate::view_state::ViewState;

/// Command identifier (u16).
pub type CommandId = u16;
