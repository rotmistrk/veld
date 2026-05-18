use super::{KeyMod, MouseAction, MouseButton};
use crate::geometry::Point;

/// Mouse event — coordinates are relative to receiving view (in cells).
#[derive(Clone, Debug)]
pub struct MouseEvent {
    action: MouseAction,
    button: MouseButton,
    x: u16,
    y: u16,
    abs_x: u16,
    abs_y: u16,
    /// Sub-cell pixel offset X. None for terminal backends.
    sub_x: Option<u8>,
    /// Sub-cell pixel offset Y. None for terminal backends.
    sub_y: Option<u8>,
    modifiers: KeyMod,
}

impl MouseEvent {
    pub fn new(
        action: MouseAction,
        button: MouseButton,
        pos: Point,
        abs_pos: Point,
        sub_x: Option<u8>,
        sub_y: Option<u8>,
        modifiers: KeyMod,
    ) -> Self {
        Self {
            action,
            button,
            x: pos.x(),
            y: pos.y(),
            abs_x: abs_pos.x(),
            abs_y: abs_pos.y(),
            sub_x,
            sub_y,
            modifiers,
        }
    }

    pub fn action(&self) -> MouseAction {
        self.action
    }
    pub fn button(&self) -> MouseButton {
        self.button
    }
    pub fn x(&self) -> u16 {
        self.x
    }
    pub fn y(&self) -> u16 {
        self.y
    }
    pub fn abs_x(&self) -> u16 {
        self.abs_x
    }
    pub fn abs_y(&self) -> u16 {
        self.abs_y
    }
    pub fn sub_x(&self) -> Option<u8> {
        self.sub_x
    }
    pub fn sub_y(&self) -> Option<u8> {
        self.sub_y
    }
    pub fn modifiers(&self) -> KeyMod {
        self.modifiers
    }
}
