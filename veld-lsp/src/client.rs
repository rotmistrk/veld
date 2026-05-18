//! LspClient — manages a single language server process.
//!
//! Spawns the server, creates reader/writer/stderr threads.
//! Reader thread parses Content-Length framed messages and sends them
//! to the main thread via mpsc channel + waker.wake().

/// State of an LSP server connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerState {
    Starting,
    Initializing,
    Ready,
    ShuttingDown,
    Dead,
}
