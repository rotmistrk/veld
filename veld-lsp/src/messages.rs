//! LSP message types — subset needed for editor integration.

use serde::{Deserialize, Serialize};

/// An LSP message received from the server.
#[derive(Debug, Clone)]
pub enum LspMessage {
    /// Response to a client request.
    Response { id: i64, result: serde_json::Value },
    /// Error response to a client request.
    Error { id: i64, code: i32, message: String },
    /// Server-initiated notification (no id).
    Notification { method: String, params: serde_json::Value },
    /// Server-initiated request (has id, needs response).
    ServerRequest {
        id: i64,
        method: String,
        params: serde_json::Value,
    },
}

/// LSP diagnostic severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    Error = 1,
    Warning = 2,
    Information = 3,
    Hint = 4,
}

/// Position in a text document (0-indexed line and character).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Position {
    pub line: u32,
    pub character: u32,
}

/// Range in a text document.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

/// A diagnostic (error, warning, etc.) from the server.
#[derive(Debug, Clone, Deserialize)]
pub struct Diagnostic {
    pub range: Range,
    pub severity: Option<u32>,
    pub message: String,
    pub source: Option<String>,
    pub code: Option<serde_json::Value>,
}

/// Parameters for textDocument/publishDiagnostics notification.
#[derive(Debug, Clone, Deserialize)]
pub struct PublishDiagnosticsParams {
    pub uri: String,
    pub diagnostics: Vec<Diagnostic>,
}

/// A completion item from the server.
#[derive(Debug, Clone, Deserialize)]
pub struct CompletionItem {
    pub label: String,
    #[serde(default)]
    pub detail: Option<String>,
    #[serde(default)]
    pub kind: Option<u32>,
    #[serde(rename = "insertText")]
    #[serde(default)]
    pub insert_text: Option<String>,
}

/// Hover content from the server.
#[derive(Debug, Clone, Deserialize)]
pub struct HoverResult {
    pub contents: serde_json::Value,
}

/// A location (file + range) from definition/references.
#[derive(Debug, Clone, Deserialize)]
pub struct Location {
    pub uri: String,
    pub range: Range,
}
