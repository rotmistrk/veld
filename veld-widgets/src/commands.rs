//! Command IDs used by veld-widgets.
//!
//! Framework-reserved range: 128–255.
//! Application commands start at 256+.

/// Status bar: display a message (payload: String).
pub const CM_STATUS_MESSAGE: u16 = 140;

/// Status bar: display a toast (payload: String).
pub const CM_TOAST: u16 = 141;

/// Confirm dialog: request confirmation (payload: String prompt).
pub const CM_CONFIRM: u16 = 142;

/// Confirm dialog: response (payload: bool).
pub const CM_CONFIRM_RESPONSE: u16 = 143;
