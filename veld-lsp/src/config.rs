//! LSP server configuration — language → command mapping.
//!
//! Default configs for common languages. User can override via config file.

use crate::registry::ServerConfig;

/// Default server configurations for common languages.
pub fn defaults() -> Vec<ServerConfig> {
    vec![
        ServerConfig {
            language_id: "rust".to_owned(),
            command: "rust-analyzer".to_owned(),
            args: vec![],
            extensions: vec!["rs".to_owned()],
        },
        ServerConfig {
            language_id: "typescript".to_owned(),
            command: "typescript-language-server".to_owned(),
            args: vec!["--stdio".to_owned()],
            extensions: vec!["ts".to_owned(), "tsx".to_owned()],
        },
        ServerConfig {
            language_id: "go".to_owned(),
            command: "gopls".to_owned(),
            args: vec![],
            extensions: vec!["go".to_owned()],
        },
    ]
}
