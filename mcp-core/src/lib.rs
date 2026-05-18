//! mcp-core — Model Context Protocol for veld.
//!
//! Architecture (from kairn f4):
//! - McpDispatcher: stateless request→response (no I/O, no threads)
//! - McpCommandQueue: shared queue + Waker + synchronous reply
//! - Listener: Unix socket server, per-client threads
//! - Bridge: stdin/stdout ↔ Unix socket (separate process mode)
//! - Agent file: merges veld MCP entry into .kiro/agents/
//! - Socket path: SHA256(project_root) → unique socket

pub mod agent_file;
pub mod bridge;
pub mod dispatcher;
pub mod editor_tools;
pub mod jsonrpc;
pub mod listener;
pub mod protocol;
pub mod session;
pub mod socket_path;
pub mod tool;

#[cfg(test)]
mod tests;
