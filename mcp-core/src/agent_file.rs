//! Agent file generation — merges veld MCP server into `.kiro/agents/`.
//!
//! Does NOT replace existing config. Adds `mcpServers.veld` entry only.

use std::path::Path;

use serde_json::{json, Value};

/// Ensure `.kiro/agents/veld.json` exists with the veld MCP server entry.
///
/// If the file exists, merges `mcpServers.veld` into it.
/// If not, creates a minimal config.
pub fn ensure_agent_file(root: &Path) {
    let agents_dir = root.join(".kiro/agents");
    if std::fs::create_dir_all(&agents_dir).is_err() {
        return;
    }

    let file_path = agents_dir.join("veld.json");
    let bin = std::env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| "veld".to_owned());

    let veld_server = json!({
        "command": bin,
        "args": ["--mcp-connect"],
        "env": {"VELD_MCP_SOCKET": "${VELD_MCP_SOCKET}"}
    });

    let mut config = load_existing(&file_path).unwrap_or_else(|| json!({}));

    // Merge mcpServers.veld — preserve everything else
    let servers = config
        .as_object_mut()
        .and_then(|obj| obj.entry("mcpServers").or_insert_with(|| json!({})).as_object_mut());
    if let Some(servers) = servers {
        servers.insert("veld".to_owned(), veld_server);
    }

    // Ensure minimal fields exist (don't overwrite if present)
    if let Some(obj) = config.as_object_mut() {
        obj.entry("name").or_insert_with(|| json!("veld"));
        obj.entry("tools").or_insert_with(|| json!(["*"]));
        obj.entry("allowedTools").or_insert_with(|| json!(["@veld"]));
    }

    let json = serde_json::to_string_pretty(&config).unwrap_or_default();
    let _ = std::fs::write(&file_path, json);
}

fn load_existing(path: &Path) -> Option<Value> {
    let content = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}
