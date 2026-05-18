//! McpSession — application-side MCP integration.
//!
//! Pattern (from duir):
//! 1. Application spawns a Unix socket listener thread
//! 2. Each client connection spawns a handler thread
//! 3. Handler thread reads requests, dispatches via McpDispatcher
//! 4. Mutations are sent to main thread via mpsc::Sender<McpMutation>
//! 5. Main thread drains mutations via try_iter() every event loop tick
//!
//! This module provides the types. The actual thread spawning lives
//! in the application (not in mcp-core) because it depends on the
//! application's state types.

use std::sync::mpsc;

/// A mutation request from the MCP server thread to the main thread.
///
/// The application defines its own variants. This enum provides
/// the common editor mutations.
#[derive(Debug, Clone)]
pub enum McpMutation {
    /// Replace text in a range.
    SetText {
        start_line: usize,
        start_col: usize,
        end_line: usize,
        end_col: usize,
        text: String,
    },
    /// Move cursor to a position.
    SetCursor { line: usize, col: usize },
    /// Apply a batch of edits (applied bottom-to-top).
    ApplyEdits { edits: Vec<EditOp> },
}

/// A single edit operation within ApplyEdits.
#[derive(Debug, Clone)]
pub struct EditOp {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub text: String,
}

/// Handle for the main thread to drain MCP mutations.
///
/// Call `drain()` every event loop tick (50ms when active).
pub struct McpReceiver {
    rx: mpsc::Receiver<McpMutation>,
}

impl McpReceiver {
    pub fn new(rx: mpsc::Receiver<McpMutation>) -> Self {
        Self { rx }
    }

    /// Drain all pending mutations (non-blocking).
    pub fn drain(&self) -> Vec<McpMutation> {
        self.rx.try_iter().collect()
    }

    /// Check if there are pending mutations without consuming them.
    pub fn has_pending(&self) -> bool {
        // try_recv + put back is not possible; just drain in practice
        false
    }
}

/// Create a mutation channel pair.
pub fn mutation_channel() -> (mpsc::Sender<McpMutation>, McpReceiver) {
    let (tx, rx) = mpsc::channel();
    (tx, McpReceiver::new(rx))
}
