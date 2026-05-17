use std::any::Any;

use super::{CommandId, KeyEvent, MouseEvent, ViewId};

/// Event variants.
pub enum Event {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Resize(u16, u16),
    Tick,
    Command {
        id: CommandId,
        data: Option<Box<dyn Any + Send>>,
    },
    Directed {
        target: ViewId,
        payload: Box<dyn Any + Send>,
    },
    Quit,
    Suspend,
    Resume,
    FocusIn,
    FocusOut,
    Paste(String),
    DisplayChanged,
}
