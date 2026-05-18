//! Tests for MCP JSON-RPC and protocol types.

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::editor_tools::all_editor_tools;
    use crate::jsonrpc::{Request, RequestId, Response};
    use crate::protocol::{InitializeParams, ToolCallParams, ToolCallResult, ToolDefinition};
    use crate::tool::Tool;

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

    #[test]
    fn all_editor_tools_registered() {
        let tools = all_editor_tools();
        assert_eq!(tools.len(), 6);
        let names: Vec<&str> = tools.iter().map(|t| t.name()).collect();
        assert!(names.contains(&"get_text"));
        assert!(names.contains(&"set_text"));
        assert!(names.contains(&"get_cursor"));
        assert!(names.contains(&"set_cursor"));
        assert!(names.contains(&"get_diagnostics"));
        assert!(names.contains(&"apply_edit"));
    }

    #[test]
    fn editor_tools_have_schemas() {
        let tools = all_editor_tools();
        for tool in &tools {
            let schema = tool.input_schema();
            assert_eq!(schema["type"], "object");
        }
    }

    #[test]
    fn editor_tools_return_not_connected() {
        let tools = all_editor_tools();
        for tool in &tools {
            let result = tool.execute(json!({}));
            assert!(result.is_error());
        }
    }

    #[test]
    fn dispatcher_initialize() {
        let mut d = crate::dispatcher::McpDispatcher::new("test", "0.1");
        d.add_tools(all_editor_tools());
        let req = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
        let resp = d.dispatch_raw(req).unwrap();
        assert!(resp.contains("protocolVersion"));
        assert!(resp.contains("test"));
    }

    #[test]
    fn dispatcher_tools_list() {
        let mut d = crate::dispatcher::McpDispatcher::new("test", "0.1");
        d.add_tools(all_editor_tools());
        let req = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
        let resp = d.dispatch_raw(req).unwrap();
        assert!(resp.contains("get_text"));
        assert!(resp.contains("apply_edit"));
    }

    #[test]
    fn dispatcher_tools_call() {
        let mut d = crate::dispatcher::McpDispatcher::new("test", "0.1");
        d.add_tools(all_editor_tools());
        let req = r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_cursor","arguments":{}}}"#;
        let resp = d.dispatch_raw(req).unwrap();
        assert!(resp.contains("not connected"));
    }

    #[test]
    fn dispatcher_unknown_method() {
        let d = crate::dispatcher::McpDispatcher::new("test", "0.1");
        let req = r#"{"jsonrpc":"2.0","id":4,"method":"foo/bar"}"#;
        let resp = d.dispatch_raw(req).unwrap();
        assert!(resp.contains("method not found"));
    }

    #[test]
    fn mutation_channel_drain() {
        let (tx, rx) = crate::session::mutation_channel();
        tx.send(crate::session::McpMutation::SetCursor { line: 5, col: 3 })
            .unwrap();
        tx.send(crate::session::McpMutation::SetCursor { line: 10, col: 0 })
            .unwrap();
        let mutations = rx.drain();
        assert_eq!(mutations.len(), 2);
        assert!(rx.drain().is_empty());
    }

    #[test]
    fn listener_accepts_and_dispatches() {
        use std::io::{BufRead, BufReader, Write};
        use std::os::unix::net::UnixStream;

        let (tx, _rx) = crate::session::mutation_channel();
        let path = std::env::temp_dir().join(format!("veld-test-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);

        let tools = crate::editor_tools::all_editor_tools();
        crate::listener::start_listener(&path, tools, tx, "test", "0.1").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(50));

        let mut stream = UnixStream::connect(&path).unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(2)))
            .unwrap();

        // Initialize
        writeln!(
            stream,
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{}}}}"#
        )
        .unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut resp = String::new();
        reader.read_line(&mut resp).unwrap();
        assert!(resp.contains("protocolVersion"));

        // tools/list
        writeln!(stream, r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list"}}"#).unwrap();
        resp.clear();
        reader.read_line(&mut resp).unwrap();
        assert!(resp.contains("get_text"));

        let _ = std::fs::remove_file(&path);
    }
}
