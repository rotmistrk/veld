//! Event types and dispatch infrastructure.

use std::any::Any;
use std::sync::{Arc, Mutex};

/// Command identifier.
pub type CommandId = u16;

/// Keyboard modifier flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyMod {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

/// Key code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyCode {
    Char(char),
    F(u8),
    Enter,
    Esc,
    Backspace,
    Delete,
    Tab,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
}

/// Key event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    pub code: KeyCode,
    pub modifiers: KeyMod,
}

/// Mouse button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    None,
}

/// Mouse action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseAction {
    Press,
    Release,
    Move,
    ScrollUp,
    ScrollDown,
}

/// Mouse event — coordinates are relative to receiving view (in cells).
#[derive(Clone, Debug)]
pub struct MouseEvent {
    pub action: MouseAction,
    pub button: MouseButton,
    /// Cell X relative to receiving view.
    pub x: u16,
    /// Cell Y relative to receiving view.
    pub y: u16,
    /// Absolute cell X (screen coordinates).
    pub abs_x: u16,
    /// Absolute cell Y (screen coordinates).
    pub abs_y: u16,
    /// Sub-cell pixel offset X (0 = left edge). None for terminal backends.
    pub sub_x: Option<u8>,
    /// Sub-cell pixel offset Y (0 = top edge). None for terminal backends.
    pub sub_y: Option<u8>,
    pub modifiers: KeyMod,
}

/// View identity.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ViewId(u64);

impl ViewId {
    pub fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

impl Default for ViewId {
    fn default() -> Self {
        Self::new()
    }
}

/// Event variants.
pub enum Event {
    Key(KeyEvent),
    Mouse(MouseEvent),
    /// Terminal/window resized (new size in cells).
    Resize(u16, u16),
    /// Periodic tick for animations/polling.
    Tick,
    /// Application-defined command.
    Command {
        id: CommandId,
        data: Option<Box<dyn Any + Send>>,
    },
    /// Event targeted at a specific view by ID.
    Directed {
        target: ViewId,
        payload: Box<dyn Any + Send>,
    },
    /// Backend requests quit (window close, SIGHUP, disconnect).
    Quit,
    /// Backend suspended (window minimized, SIGTSTP).
    Suspend,
    /// Backend resumed (window restored, SIGCONT).
    Resume,
    /// Window/terminal gained input focus.
    FocusIn,
    /// Window/terminal lost input focus.
    FocusOut,
    /// Display properties changed (DPI, pixel size). Query DisplayInfo.
    DisplayChanged,
}

/// Result of handling an event.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HandleResult {
    Consumed,
    Ignored,
}

/// Options flags for a View.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ViewOptions {
    pub focusable: bool,
    pub preprocess: bool,
    pub postprocess: bool,
    pub modal: bool,
}

impl ViewOptions {
    pub fn focusable() -> Self {
        Self {
            focusable: true,
            ..Self::default()
        }
    }
}

// ─── ParentHandle ───────────────────────────────────────

/// Everything a child needs from its parent. Trait, not struct.
pub trait ParentHandle: Send + Sync {
    fn put_event(&self, event: Event);
    fn mark_dirty(&self);
}

/// Concrete collector used internally by GroupCore.
pub(crate) struct EventCollector {
    pending: Mutex<Vec<Event>>,
}

impl EventCollector {
    pub(crate) fn new() -> Self {
        Self {
            pending: Mutex::new(Vec::new()),
        }
    }

    #[allow(dead_code)]
    pub(crate) fn drain(&self) -> Vec<Event> {
        std::mem::take(&mut *self.pending.lock().unwrap())
    }
}

impl ParentHandle for EventCollector {
    fn put_event(&self, event: Event) {
        self.pending.lock().unwrap().push(event);
    }

    fn mark_dirty(&self) {
        // GroupCore checks dirty via tree_dirty flag; this is a no-op
        // because the real propagation is handled by GroupParentHandle.
    }
}

/// Parent handle that propagates dirty upward through the tree.
pub(crate) struct GroupParentHandle {
    pub(crate) collector: Arc<EventCollector>,
    pub(crate) tree_dirty: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) parent: Option<Arc<dyn ParentHandle>>,
}

impl ParentHandle for GroupParentHandle {
    fn put_event(&self, event: Event) {
        self.collector.put_event(event);
    }

    fn mark_dirty(&self) {
        use std::sync::atomic::Ordering;
        if !self.tree_dirty.swap(true, Ordering::Relaxed) {
            if let Some(p) = &self.parent {
                p.mark_dirty();
            }
        }
    }
}
