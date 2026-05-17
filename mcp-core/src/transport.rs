//! MCP Transport — pluggable communication layer.

use std::io;

/// Transport for MCP messages. Pluggable: stdio, unix socket, TCP.
pub trait Transport: Send {
    /// Read one JSON-RPC message (blocking).
    fn read_message(&mut self) -> io::Result<String>;
    /// Write one JSON-RPC message.
    fn write_message(&mut self, msg: &str) -> io::Result<()>;
    /// Close the transport.
    fn close(&mut self) -> io::Result<()>;
}
