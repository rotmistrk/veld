//! MCP protocol — initialize, tool listing, tool invocation.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Server capabilities advertised during initialize.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ServerCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<ToolsCapability>,
}

/// Tools capability.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ToolsCapability {
    #[serde(default)]
    pub list_changed: bool,
}

/// Initialize request params.
#[derive(Clone, Debug, Deserialize)]
pub struct InitializeParams {
    #[serde(default)]
    pub protocol_version: String,
    #[serde(default)]
    pub client_info: Option<ClientInfo>,
}

/// Client info sent during initialize.
#[derive(Clone, Debug, Deserialize)]
pub struct ClientInfo {
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
}

/// Initialize response result.
#[derive(Clone, Debug, Serialize)]
pub struct InitializeResult {
    pub protocol_version: String,
    pub capabilities: ServerCapabilities,
    pub server_info: ServerInfo,
}

/// Server info returned during initialize.
#[derive(Clone, Debug, Serialize)]
pub struct ServerInfo {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// Tool definition for tools/list response.
#[derive(Clone, Debug, Serialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    #[serde(rename = "inputSchema")]
    pub input_schema: Value,
}

/// tools/call request params.
#[derive(Clone, Debug, Deserialize)]
pub struct ToolCallParams {
    pub name: String,
    #[serde(default)]
    pub arguments: Value,
}

/// tools/call response content item.
#[derive(Clone, Debug, Serialize)]
pub struct ContentItem {
    #[serde(rename = "type")]
    pub content_type: String,
    pub text: String,
}

/// tools/call response result.
#[derive(Clone, Debug, Serialize)]
pub struct ToolCallResult {
    pub content: Vec<ContentItem>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub is_error: bool,
}

impl ToolCallResult {
    pub fn text(s: &str) -> Self {
        Self {
            content: vec![ContentItem {
                content_type: "text".to_owned(),
                text: s.to_owned(),
            }],
            is_error: false,
        }
    }
    pub fn error(s: &str) -> Self {
        Self {
            content: vec![ContentItem {
                content_type: "text".to_owned(),
                text: s.to_owned(),
            }],
            is_error: true,
        }
    }
}
