//! mcp-core — Model Context Protocol for veld.
//!
//! Architecture (from duir/kairn pattern):
//! - McpDispatcher: stateless request→response (no I/O, no threads)
//! - McpSession/McpMutation: channel-based integration with event loop
//! - Bridge: stdin/stdout ↔ Unix socket (separate process mode)
//!
//! The application owns threading and I/O. mcp-core provides protocol logic.

pub mod bridge;
pub mod dispatcher;
pub mod editor_tools;
pub mod jsonrpc;
pub mod listener;
pub mod protocol;
pub mod session;
pub mod tool;

#[cfg(test)]
mod tests;
