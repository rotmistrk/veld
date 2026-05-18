//! MsgLevel — severity level for application messages.

/// Severity level for messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsgLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl MsgLevel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Debug => "DBG",
            Self::Info => "INF",
            Self::Warn => "WRN",
            Self::Error => "ERR",
        }
    }
}
