//! LSP message types — subset needed for editor integration.
//!
//! We don't implement the full LSP spec. Only what veld needs:
//! - Initialize/Initialized
//! - textDocument/didOpen, didChange, didClose
//! - textDocument/publishDiagnostics (notification from server)
//! - textDocument/completion (request/response)
//! - textDocument/hover
//! - textDocument/definition

use serde::{Deserialize, Serialize};

/// An LSP message received from the server.
#[derive(Debug, Clone)]
pub enum LspMessage {
    /// Response to a request we sent.
    Response { id: i64, result: serde_json::Value },
    /// Error response.
    Error { id: i64, code: i32, message: String },
    /// Notification (no id, no response expected).
    Notification { method: String, params: serde_json::Value },
}

/// Diagnostic severity (matches LSP spec values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    Error = 1,
    Warning = 2,
    Information = 3,
    Hint = 4,
}

/// A position in a text document (0-indexed line and character).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Position {
    pub line: u32,
    pub character: u32,
}

/// A range in a text document.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

/// A diagnostic (error/warning) from the language server.
#[derive(Debug, Clone, Deserialize)]
pub struct Diagnostic {
    pub range: Range,
    #[serde(default)]
    pub severity: Option<u32>,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub code: Option<serde_json::Value>,
}

/// publishDiagnostics notification params.
#[derive(Debug, Clone, Deserialize)]
pub struct PublishDiagnosticsParams {
    pub uri: String,
    pub diagnostics: Vec<Diagnostic>,
}
