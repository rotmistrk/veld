//! veld-lsp — Language Server Protocol client for veld.
//!
//! Spawns language servers, communicates via Content-Length framed JSON-RPC,
//! and delivers notifications/responses to the main thread via channels + Waker.
//!
//! Architecture:
//! - LspClient: per-server instance (reader/writer/stderr threads)
//! - LspRegistry: manages server lifecycle per language
//! - Framing: Content-Length encode/decode
//! - Messages: LSP-specific types (Diagnostics, Completion, Hover, Location)
//! - Protocol: initialize, document sync, request builders
//! - Config: default server configurations per language

pub mod client;
pub mod config;
pub mod framing;
pub mod messages;
mod protocol;
pub mod registry;

#[cfg(test)]
mod integration_tests;
#[cfg(test)]
mod tests;

pub use client::{LspClient, ServerState};
pub use messages::{
    CompletionItem, Diagnostic, DiagnosticSeverity, HoverResult, Location, LspMessage, Position,
    PublishDiagnosticsParams, Range,
};
pub use registry::{LspRegistry, ServerConfig};
