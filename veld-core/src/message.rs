//! Message — application-level message with level, origin, and text.

use std::time::{SystemTime, UNIX_EPOCH};

pub use crate::msg_level::MsgLevel;

/// An application message with level, origin, and text.
#[derive(Clone, Debug)]
pub struct Message {
    level: MsgLevel,
    origin: &'static str,
    text: String,
    timestamp: u64,
    count: u32,
}

impl Message {
    pub fn new(level: MsgLevel, origin: &'static str, text: impl Into<String>) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self {
            level,
            origin,
            text: text.into(),
            timestamp,
            count: 1,
        }
    }

    pub fn info(origin: &'static str, text: impl Into<String>) -> Self {
        Self::new(MsgLevel::Info, origin, text)
    }

    pub fn warn(origin: &'static str, text: impl Into<String>) -> Self {
        Self::new(MsgLevel::Warn, origin, text)
    }

    pub fn error(origin: &'static str, text: impl Into<String>) -> Self {
        Self::new(MsgLevel::Error, origin, text)
    }

    pub fn level(&self) -> MsgLevel {
        self.level
    }
    pub fn origin(&self) -> &'static str {
        self.origin
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn timestamp(&self) -> u64 {
        self.timestamp
    }
    pub fn count(&self) -> u32 {
        self.count
    }
    pub fn increment(&mut self) {
        self.count += 1;
    }
}
