//! LspRegistry — manages server lifecycle per language.
//!
//! One server per language. State machine:
//! Starting → Initializing → Ready → ShuttingDown → Dead
//!
//! Handles: auto-start on file open, restart on crash, graceful shutdown.

use crate::client::ServerState;

/// Configuration for a language server.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// Language identifier (e.g., "rust", "typescript").
    pub language_id: String,
    /// Command to start the server.
    pub command: String,
    /// Arguments to the command.
    pub args: Vec<String>,
    /// File extensions that trigger this server.
    pub extensions: Vec<String>,
}

/// Registry entry for a running or configured server.
#[derive(Debug)]
pub struct ServerEntry {
    pub config: ServerConfig,
    pub state: ServerState,
}
