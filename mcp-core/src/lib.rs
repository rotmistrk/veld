//! mcp-core — Model Context Protocol types and tool definitions.
//!
//! Protocol types and tool registry only. Transport and dispatch are
//! handled by the application's event loop (see veld-core Backend/Waker).

pub mod editor_tools;
pub mod jsonrpc;
pub mod protocol;
pub mod tool;

#[cfg(test)]
mod tests;
