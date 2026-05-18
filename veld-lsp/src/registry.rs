//! LspRegistry — manages server lifecycle per language.
//!
//! One server per language. Auto-starts on file open, restarts on crash.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use veld_core::waker::Waker;

use crate::client::{LspClient, ServerState};
use crate::messages::LspMessage;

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
struct ServerEntry {
    config: ServerConfig,
    client: Option<LspClient>,
    init_id: Option<i64>,
}

/// Manages multiple language servers.
pub struct LspRegistry {
    servers: HashMap<String, ServerEntry>,
    waker: Arc<dyn Waker>,
    root_uri: String,
}

impl LspRegistry {
    pub fn new(configs: Vec<ServerConfig>, waker: Arc<dyn Waker>, root_path: &Path) -> Self {
        let root_uri = format!("file://{}", root_path.display());
        let mut servers = HashMap::new();
        for cfg in configs {
            let lang = cfg.language_id.clone();
            servers.insert(
                lang,
                ServerEntry {
                    config: cfg,
                    client: None,
                    init_id: None,
                },
            );
        }
        Self {
            servers,
            waker,
            root_uri,
        }
    }

    /// Find language_id for a file extension.
    pub fn language_for_extension(&self, ext: &str) -> Option<&str> {
        for entry in self.servers.values() {
            if entry.config.extensions.iter().any(|e| e == ext) {
                return Some(&entry.config.language_id);
            }
        }
        None
    }

    /// Ensure a server is running for the given language. Returns true if ready.
    pub fn ensure_started(&mut self, language_id: &str) -> bool {
        let Some(entry) = self.servers.get_mut(language_id) else {
            return false;
        };
        if let Some(client) = &entry.client {
            return client.state() == ServerState::Ready;
        }
        // Start the server
        let cfg = &entry.config;
        let cwd = Path::new(".");
        match LspClient::spawn(&cfg.command, &cfg.args, cwd, self.waker.clone()) {
            Ok(mut client) => {
                let id = client.initialize(&self.root_uri);
                client.set_state(ServerState::Initializing);
                entry.init_id = Some(id);
                entry.client = Some(client);
                false
            }
            Err(e) => {
                log::error!("Failed to start LSP server '{}': {}", cfg.command, e);
                false
            }
        }
    }

    /// Get a reference to the client for a language (if ready).
    pub fn client(&self, language_id: &str) -> Option<&LspClient> {
        let entry = self.servers.get(language_id)?;
        let client = entry.client.as_ref()?;
        if client.state() == ServerState::Ready {
            Some(client)
        } else {
            None
        }
    }

    /// Get a mutable reference to the client for a language (if ready).
    pub fn client_mut(&mut self, language_id: &str) -> Option<&mut LspClient> {
        let entry = self.servers.get_mut(language_id)?;
        let client = entry.client.as_mut()?;
        if client.state() == ServerState::Ready {
            Some(client)
        } else {
            None
        }
    }

    /// Poll all servers for messages. Returns (language_id, messages).
    pub fn poll_all(&mut self) -> Vec<(String, Vec<LspMessage>)> {
        let mut results = Vec::new();
        for (lang, entry) in &mut self.servers {
            let Some(client) = &mut entry.client else {
                continue;
            };
            // Check if dead
            if !client.is_alive() && client.state() != ServerState::Dead {
                client.set_state(ServerState::Dead);
                entry.init_id = None;
            }
            let msgs = client.poll();
            if msgs.is_empty() {
                continue;
            }
            // Handle initialize response
            if client.state() == ServerState::Initializing {
                for msg in &msgs {
                    if let LspMessage::Response { id, .. } = msg {
                        if Some(*id) == entry.init_id {
                            client.initialized();
                            client.set_state(ServerState::Ready);
                            entry.init_id = None;
                        }
                    }
                }
            }
            results.push((lang.clone(), msgs));
        }
        results
    }

    /// Shutdown all servers gracefully.
    pub fn shutdown_all(&mut self) {
        for entry in self.servers.values_mut() {
            if let Some(client) = &mut entry.client {
                if client.state() == ServerState::Ready {
                    client.shutdown();
                }
            }
        }
    }

    /// Get server state for a language.
    pub fn state(&self, language_id: &str) -> ServerState {
        self.servers
            .get(language_id)
            .and_then(|e| e.client.as_ref())
            .map(|c| c.state())
            .unwrap_or(ServerState::Dead)
    }
}
