//! veld-lsp — Language Server Protocol client for veld.
//!
//! Spawns language servers, communicates via Content-Length framed JSON-RPC,
//! and delivers notifications/responses to the main thread via channels + Waker.
//!
//! Architecture:
//! - LspClient: per-server instance (reader/writer/stderr threads)
//! - LspRegistry: manages server lifecycle per language
//! - Framing: Content-Length encode/decode
//! - Messages: LSP-specific types (Initialize, Diagnostics, Completion, etc.)

pub mod client;
pub mod config;
pub mod framing;
pub mod messages;
pub mod registry;
