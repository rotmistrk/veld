//! Integration tests for MCP server + stdio transport.

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use crate::editor_tools::all_editor_tools;
    use crate::server::McpServer;
    use crate::stdio_transport::StdioTransport;
    use crate::transport::Transport;

    fn make_message(json: &str) -> String {
        format!("Content-Length: {}\r\n\r\n{}", json.len(), json)
    }

    fn server_with_tools() -> McpServer {
        let mut server = McpServer::new("test-server", "0.1.0");
        server.add_tools(all_editor_tools());
        server
    }

    #[test]
    fn stdio_transport_roundtrip() {
        let msg = r#"{"jsonrpc":"2.0","id":1,"method":"test"}"#;
        let input = make_message(msg);
        let reader: Box<dyn std::io::Read + Send> = Box::new(Cursor::new(input.into_bytes()));
        let writer: Box<dyn std::io::Write + Send> = Box::new(Vec::<u8>::new());
        let mut transport = StdioTransport::from_parts(reader, writer);
        let received = transport.read_message().unwrap();
        assert_eq!(received, msg);
    }

    #[test]
    fn stdio_transport_write() {
        let reader: Box<dyn std::io::Read + Send> = Box::new(Cursor::new(Vec::new()));
        let buf = Vec::<u8>::new();
        let writer: Box<dyn std::io::Write + Send> = Box::new(buf);
        let mut transport = StdioTransport::from_parts(reader, writer);
        transport.write_message("hello").unwrap();
    }

    #[test]
    fn server_initialize() {
        let server = server_with_tools();
        let req = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#;
        let input = make_message(req);
        let reader: Box<dyn std::io::Read + Send> = Box::new(Cursor::new(input.into_bytes()));
        let output = Vec::<u8>::new();
        let writer: Box<dyn std::io::Write + Send> = Box::new(output);
        let mut transport = StdioTransport::from_parts(reader, writer);
        server.run(&mut transport).unwrap();
    }

    #[test]
    fn server_tools_list() {
        let server = server_with_tools();
        let req = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
        let input = make_message(req);
        let reader: Box<dyn std::io::Read + Send> = Box::new(Cursor::new(input.into_bytes()));
        let output: Vec<u8> = Vec::new();
        let writer: Box<dyn std::io::Write + Send> = Box::new(output);
        let mut transport = StdioTransport::from_parts(reader, writer);
        server.run(&mut transport).unwrap();
    }

    #[test]
    fn server_tools_call() {
        let server = server_with_tools();
        let req = r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_cursor","arguments":{}}}"#;
        let input = make_message(req);
        let reader: Box<dyn std::io::Read + Send> = Box::new(Cursor::new(input.into_bytes()));
        let output: Vec<u8> = Vec::new();
        let writer: Box<dyn std::io::Write + Send> = Box::new(output);
        let mut transport = StdioTransport::from_parts(reader, writer);
        server.run(&mut transport).unwrap();
    }

    #[test]
    fn server_unknown_method() {
        let server = server_with_tools();
        let req = r#"{"jsonrpc":"2.0","id":4,"method":"unknown/thing"}"#;
        let input = make_message(req);
        let reader: Box<dyn std::io::Read + Send> = Box::new(Cursor::new(input.into_bytes()));
        let output: Vec<u8> = Vec::new();
        let writer: Box<dyn std::io::Write + Send> = Box::new(output);
        let mut transport = StdioTransport::from_parts(reader, writer);
        server.run(&mut transport).unwrap();
    }
}
