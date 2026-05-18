//! McpServer — JSON-RPC dispatch loop for MCP.

use serde_json::json;

use crate::jsonrpc::{Request, RequestId, Response, METHOD_NOT_FOUND};
use crate::protocol::{
    InitializeResult, ServerCapabilities, ServerInfo, ToolCallParams, ToolCallResult, ToolDefinition, ToolsCapability,
};
use crate::tool::Tool;
use crate::transport::Transport;

/// MCP server that dispatches requests to registered tools.
pub struct McpServer {
    tools: Vec<Box<dyn Tool>>,
    server_name: String,
    server_version: String,
}

impl McpServer {
    pub fn new(name: &str, version: &str) -> Self {
        Self {
            tools: Vec::new(),
            server_name: name.to_owned(),
            server_version: version.to_owned(),
        }
    }

    pub fn add_tool(&mut self, tool: Box<dyn Tool>) {
        self.tools.push(tool);
    }

    pub fn add_tools(&mut self, tools: Vec<Box<dyn Tool>>) {
        self.tools.extend(tools);
    }

    /// Run the server loop. Blocks until transport closes.
    pub fn run(&self, transport: &mut dyn Transport) -> std::io::Result<()> {
        loop {
            let msg = match transport.read_message() {
                Ok(m) => m,
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(e) => return Err(e),
            };
            let resp = self.handle_message(&msg);
            if let Some(r) = resp {
                let out = serde_json::to_string(&r).map_err(std::io::Error::other)?;
                transport.write_message(&out)?;
            }
        }
        Ok(())
    }

    fn handle_message(&self, msg: &str) -> Option<Response> {
        let req: Request = match serde_json::from_str(msg) {
            Ok(r) => r,
            Err(_) => return Some(Response::error(RequestId::Int(0), -32700, "parse error")),
        };
        let resp = self.dispatch(&req);
        Some(resp)
    }

    fn dispatch(&self, req: &Request) -> Response {
        match req.method() {
            "initialize" => self.handle_initialize(req),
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
        let val = json!({"tools": defs});
        Response::success(req.id().clone(), val)
    }

    fn handle_tools_call(&self, req: &Request) -> Response {
        let params: ToolCallParams = match req.params().and_then(|p| serde_json::from_value(p.clone()).ok()) {
            Some(p) => p,
            None => return Response::error(req.id().clone(), -32602, "invalid params"),
        };
        let tool = self.tools.iter().find(|t| t.name() == params.name);
        match tool {
            Some(t) => {
                let result = t.execute(params.arguments);
                let call_result = ToolCallResult {
                    content: result
                        .content()
                        .iter()
                        .map(|c| match c {
                            crate::tool::ToolContent::Text(s) => crate::protocol::ContentItem {
                                content_type: "text".to_owned(),
                                text: s.clone(),
                            },
                            crate::tool::ToolContent::Image { data, mime_type } => crate::protocol::ContentItem {
                                content_type: format!("image/{mime_type}"),
                                text: data.clone(),
                            },
                        })
                        .collect(),
                    is_error: result.is_error(),
                };
                let val = serde_json::to_value(&call_result).unwrap_or(json!({}));
                Response::success(req.id().clone(), val)
            }
            None => Response::error(req.id().clone(), -32602, "tool not found"),
        }
    }
}
