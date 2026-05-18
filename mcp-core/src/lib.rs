//! mcp-core — Model Context Protocol implementation.
//!
//! JSON-RPC 2.0 dispatch, tool registration, pluggable transport.

pub mod editor_tools;
pub mod jsonrpc;
pub mod protocol;
pub mod server;
pub mod stdio_transport;
pub mod tool;
pub mod transport;

#[cfg(test)]
mod server_tests;
#[cfg(test)]
mod tests;
