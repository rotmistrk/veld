//! Tests for MCP JSON-RPC and protocol types.

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::jsonrpc::{Request, RequestId, Response};
    use crate::protocol::{InitializeParams, ToolCallParams, ToolCallResult, ToolDefinition};

    #[test]
    fn request_roundtrip() {
        let req = Request::new(RequestId::Int(1), "tools/list", None);
        let json = serde_json::to_string(&req).unwrap();
        let parsed: Request = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.method(), "tools/list");
        assert_eq!(parsed.id(), &RequestId::Int(1));
    }

    #[test]
    fn response_success() {
        let resp = Response::success(RequestId::Int(1), json!({"tools": []}));
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("\"result\""));
        assert!(!json.contains("\"error\""));
    }

    #[test]
    fn response_error() {
        let resp = Response::error(RequestId::Str("abc".into()), -32601, "not found");
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("\"error\""));
        assert!(json.contains("-32601"));
    }

    #[test]
    fn tool_call_params_deserialize() {
        let raw = json!({"name": "get_text", "arguments": {"line": 5}});
        let params: ToolCallParams = serde_json::from_value(raw).unwrap();
        assert_eq!(params.name, "get_text");
        assert_eq!(params.arguments["line"], 5);
    }

    #[test]
    fn tool_definition_serialize() {
        let td = ToolDefinition {
            name: "read_file".to_owned(),
            description: "Read a file".to_owned(),
            input_schema: json!({"type": "object", "properties": {"path": {"type": "string"}}}),
        };
        let json = serde_json::to_value(&td).unwrap();
        assert_eq!(json["name"], "read_file");
        assert_eq!(json["inputSchema"]["type"], "object");
    }

    #[test]
    fn tool_call_result_text() {
        let r = ToolCallResult::text("hello");
        let json = serde_json::to_value(&r).unwrap();
        assert_eq!(json["content"][0]["text"], "hello");
        assert_eq!(json["content"][0]["type"], "text");
    }

    #[test]
    fn initialize_params_deserialize() {
        let raw = json!({"protocolVersion": "2024-11-05", "clientInfo": {"name": "test"}});
        let _params: InitializeParams = serde_json::from_value(raw).unwrap();
    }
}
