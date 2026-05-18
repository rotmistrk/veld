//! Tests for LSP framing and message parsing.

#[cfg(test)]
mod unit {
    use std::io::Cursor;

    use crate::framing;

    #[test]
    fn encode_decode_roundtrip() {
        let msg = r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#;
        let encoded = framing::encode(msg);
        let mut reader = Cursor::new(encoded);
        let decoded = framing::decode(&mut reader).unwrap_or_else(|e| panic!("decode: {e}"));
        assert_eq!(decoded, msg);
    }

    #[test]
    fn decode_multiple_messages() {
        let msg1 = r#"{"id":1}"#;
        let msg2 = r#"{"id":2}"#;
        let mut data = framing::encode(msg1);
        data.extend(framing::encode(msg2));
        let mut reader = Cursor::new(data);
        let d1 = framing::decode(&mut reader).unwrap_or_else(|e| panic!("msg1: {e}"));
        let d2 = framing::decode(&mut reader).unwrap_or_else(|e| panic!("msg2: {e}"));
        assert_eq!(d1, msg1);
        assert_eq!(d2, msg2);
    }

    #[test]
    fn decode_eof_returns_error() {
        let mut reader = Cursor::new(Vec::<u8>::new());
        assert!(framing::decode(&mut reader).is_err());
    }

    #[test]
    fn parse_response() {
        let json = r#"{"jsonrpc":"2.0","id":42,"result":{"capabilities":{}}}"#;
        let v: serde_json::Value = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
        let id = v.get("id").and_then(|i| i.as_i64());
        assert_eq!(id, Some(42));
        assert!(v.get("result").is_some());
    }

    #[test]
    fn parse_notification() {
        let json = r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///test.rs","diagnostics":[]}}"#;
        let v: serde_json::Value = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
        let method = v.get("method").and_then(|m| m.as_str());
        assert_eq!(method, Some("textDocument/publishDiagnostics"));
    }

    #[test]
    fn parse_diagnostics_params() {
        let json = r#"{"uri":"file:///test.rs","diagnostics":[{"range":{"start":{"line":0,"character":5},"end":{"line":0,"character":10}},"severity":1,"message":"error here"}]}"#;
        let params: crate::messages::PublishDiagnosticsParams =
            serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(params.uri, "file:///test.rs");
        assert_eq!(params.diagnostics.len(), 1);
        assert_eq!(params.diagnostics[0].message, "error here");
        assert_eq!(params.diagnostics[0].severity, Some(1));
    }

    #[test]
    fn parse_error_response() {
        let json = r#"{"jsonrpc":"2.0","id":5,"error":{"code":-32601,"message":"method not found"}}"#;
        let v: serde_json::Value = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
        let id = v.get("id").and_then(|i| i.as_i64());
        let code = v.get("error").and_then(|e| e.get("code")).and_then(|c| c.as_i64());
        assert_eq!(id, Some(5));
        assert_eq!(code, Some(-32601));
    }

    #[test]
    fn parse_completion_item() {
        let json = r#"{"label":"println!","detail":"macro","kind":15,"insertText":"println!(\"$1\")"}"#;
        let item: crate::messages::CompletionItem = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(item.label, "println!");
        assert_eq!(item.detail.as_deref(), Some("macro"));
        assert_eq!(item.kind, Some(15));
    }

    #[test]
    fn parse_location() {
        let json = r#"{"uri":"file:///src/main.rs","range":{"start":{"line":10,"character":4},"end":{"line":10,"character":12}}}"#;
        let loc: crate::messages::Location = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(loc.uri, "file:///src/main.rs");
        assert_eq!(loc.range.start.line, 10);
        assert_eq!(loc.range.start.character, 4);
    }
}
