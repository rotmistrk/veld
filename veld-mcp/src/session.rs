//! McpSession — application-side MCP integration.
//!
//! Pattern (from kairn f4):
//! 1. MCP handler thread receives a write request
//! 2. Pushes McpRequest (action + reply channel) onto shared queue
//! 3. Wakes the event loop via Waker (pipe-fd write)
//! 4. Main thread drains queue, executes action, sends reply
//! 5. Handler thread receives reply, returns it to MCP client
//!
//! This gives synchronous request/response semantics to MCP tools
//! while keeping all state mutation on the main thread.

use std::collections::VecDeque;
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Mutex};

use serde_json::Value;

/// A request from an MCP tool to mutate app state.
pub struct McpRequest {
    pub action: McpAction,
    pub reply: SyncSender<Result<Value, String>>,
}

/// Actions the MCP server can request.
#[derive(Debug, Clone)]
pub enum McpAction {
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
    /// Get text from a range (read, but needs main thread for consistency).
    GetText { start_line: usize, end_line: usize },
    /// Get current cursor position.
    GetCursor,
    /// Get diagnostics for the active buffer.
    GetDiagnostics,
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

/// Shared command queue for MCP write operations.
///
/// MCP handler threads push requests; main thread drains and replies.
#[derive(Clone)]
pub struct McpCommandQueue {
    queue: Arc<Mutex<VecDeque<McpRequest>>>,
    waker: Arc<dyn Waker>,
}

/// Trait for waking the event loop from a background thread.
pub trait Waker: Send + Sync {
    /// Signal the event loop to wake up and process pending work.
    fn wake(&self);
}

impl McpCommandQueue {
    pub fn new(waker: Arc<dyn Waker>) -> Self {
        Self {
            queue: Arc::new(Mutex::new(VecDeque::new())),
            waker,
        }
    }

    /// Push a request and wake the event loop. Blocks until reply.
    pub fn send(&self, action: McpAction) -> Result<Value, String> {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        let req = McpRequest { action, reply: tx };
        {
            let mut q = self.queue.lock().map_err(|_| "queue mutex poisoned".to_owned())?;
            q.push_back(req);
        }
        self.waker.wake();
        rx.recv_timeout(std::time::Duration::from_secs(5))
            .map_err(|e| format!("MCP command timeout: {e}"))?
    }

    /// Drain pending requests (called from main thread).
    pub fn drain(&self) -> Vec<McpRequest> {
        if let Ok(mut q) = self.queue.lock() {
            q.drain(..).collect()
        } else {
            Vec::new()
        }
    }
}
