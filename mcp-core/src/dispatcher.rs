//! McpDispatcher — stateless JSON-RPC request → response handler.
//!
//! No I/O, no threads, no blocking. The application owns the transport
//! and calls dispatch() when a message arrives.

use serde_json::json;

use crate::jsonrpc::{Request, RequestId, Response, METHOD_NOT_FOUND};
use crate::protocol::{
    InitializeResult, ServerCapabilities, ServerInfo, ToolCallParams, ToolCallResult, ToolDefinition, ToolsCapability,
};
use crate::tool::Tool;

/// Stateless MCP dispatcher. Holds tool definitions and dispatches requests.
///
/// The application is responsible for:
/// - Reading messages from the transport (background thread)
/// - Calling `dispatch()` on the main thread (or wherever state lives)
/// - Writing responses back to the transport
pub struct McpDispatcher {
    tools: Vec<Box<dyn Tool>>,
    server_name: String,
    server_version: String,
}

impl McpDispatcher {
    pub fn new(name: &str, version: &str) -> Self {
        Self {
            tools: Vec::new(),
            server_name: name.to_owned(),
            server_version: version.to_owned(),
        }
    }

    pub fn add_tools(&mut self, tools: Vec<Box<dyn Tool>>) {
        self.tools.extend(tools);
    }

    /// Dispatch a raw JSON string. Returns None for notifications.
    pub fn dispatch_raw(&self, msg: &str) -> Option<String> {
        let req: Request = match serde_json::from_str(msg) {
            Ok(r) => r,
            Err(_) => {
                let r = Response::error(RequestId::Int(0), -32700, "parse error");
                return Some(serde_json::to_string(&r).unwrap_or_default());
            }
        };
        let resp = self.dispatch(&req);
        Some(serde_json::to_string(&resp).unwrap_or_default())
    }

    /// Dispatch a parsed request. Always returns a response.
    pub fn dispatch(&self, req: &Request) -> Response {
        match req.method() {
            "initialize" => self.handle_initialize(req),
            "notifications/initialized" => Response::success(req.id().clone(), json!(null)),
            "tools/list" => self.handle_tools_list(req),
            "tools/call" => self.handle_tools_call(req),
            _ => Response::error(req.id().clone(), METHOD_NOT_FOUND, "method not found"),
        }
    }

    fn handle_initialize(&self, req: &Request) -> Response {
        let result = InitializeResult {
            protocol_version: "2024-11-05".to_owned(),
            capabilities: ServerCapabilities {
                tools: Some(ToolsCapability { list_changed: false }),
            },
            server_info: ServerInfo {
                name: self.server_name.clone(),
                version: Some(self.server_version.clone()),
            },
        };
        let val = serde_json::to_value(&result).unwrap_or(json!({}));
        Response::success(req.id().clone(), val)
    }

    fn handle_tools_list(&self, req: &Request) -> Response {
        let defs: Vec<ToolDefinition> = self
            .tools
            .iter()
            .map(|t| ToolDefinition {
                name: t.name().to_owned(),
                description: t.description().to_owned(),
                input_schema: t.input_schema(),
            })
            .collect();
        Response::success(req.id().clone(), json!({"tools": defs}))
    }

    fn handle_tools_call(&self, req: &Request) -> Response {
        let params = match req
            .params()
            .and_then(|p| serde_json::from_value::<ToolCallParams>(p.clone()).ok())
        {
            Some(p) => p,
            None => return Response::error(req.id().clone(), -32602, "invalid params"),
        };
        match self.tools.iter().find(|t| t.name() == params.name) {
            Some(t) => {
                let result = t.execute(params.arguments);
                let call_result = ToolCallResult::from_tool_result(&result);
                let val = serde_json::to_value(&call_result).unwrap_or(json!({}));
                Response::success(req.id().clone(), val)
            }
            None => Response::error(req.id().clone(), -32602, "tool not found"),
        }
    }
}
