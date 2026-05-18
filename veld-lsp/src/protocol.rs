//! LSP protocol helpers — build JSON-RPC messages for common operations.

use serde_json::json;

use crate::client::LspClient;

impl LspClient {
    /// Send initialize request. Returns the request ID.
    pub fn initialize(&mut self, root_uri: &str) -> i64 {
        let id = self.next_id();
        let msg = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "initialize",
            "params": {
                "processId": std::process::id(),
                "rootUri": root_uri,
                "capabilities": capabilities(),
                "clientInfo": { "name": "veld", "version": "0.1.0" }
            }
        });
        self.send_raw(&msg.to_string());
        id
    }

    /// Send initialized notification (after initialize response).
    pub fn initialized(&self) {
        let msg = json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} });
        self.send_raw(&msg.to_string());
    }

    /// Notify server of a newly opened document.
    pub fn did_open(&self, uri: &str, language_id: &str, version: i32, text: &str) {
        let msg = json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": uri,
                    "languageId": language_id,
                    "version": version,
                    "text": text
                }
            }
        });
        self.send_raw(&msg.to_string());
    }

    /// Notify server of document changes (full sync).
    pub fn did_change(&self, uri: &str, version: i32, text: &str) {
        let msg = json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didChange",
            "params": {
                "textDocument": { "uri": uri, "version": version },
                "contentChanges": [{ "text": text }]
            }
        });
        self.send_raw(&msg.to_string());
    }

    /// Notify server of a closed document.
    pub fn did_close(&self, uri: &str) {
        let msg = json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didClose",
            "params": { "textDocument": { "uri": uri } }
        });
        self.send_raw(&msg.to_string());
    }

    /// Request completions at a position.
    pub fn completion(&mut self, uri: &str, line: u32, character: u32) -> i64 {
        self.text_document_position_request("textDocument/completion", uri, line, character)
    }

    /// Request hover info at a position.
    pub fn hover(&mut self, uri: &str, line: u32, character: u32) -> i64 {
        self.text_document_position_request("textDocument/hover", uri, line, character)
    }

    /// Request go-to-definition at a position.
    pub fn definition(&mut self, uri: &str, line: u32, character: u32) -> i64 {
        self.text_document_position_request("textDocument/definition", uri, line, character)
    }

    /// Request find-references at a position.
    pub fn references(&mut self, uri: &str, line: u32, character: u32) -> i64 {
        let id = self.next_id();
        let msg = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "textDocument/references",
            "params": {
                "textDocument": { "uri": uri },
                "position": { "line": line, "character": character },
                "context": { "includeDeclaration": true }
            }
        });
        self.send_raw(&msg.to_string());
        id
    }

    /// Request rename at a position.
    pub fn rename(&mut self, uri: &str, line: u32, character: u32, new_name: &str) -> i64 {
        let id = self.next_id();
        let msg = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "textDocument/rename",
            "params": {
                "textDocument": { "uri": uri },
                "position": { "line": line, "character": character },
                "newName": new_name
            }
        });
        self.send_raw(&msg.to_string());
        id
    }

    /// Respond to a server request (e.g., window/workDoneProgress/create).
    pub fn respond(&self, id: i64, result: serde_json::Value) {
        let msg = json!({ "jsonrpc": "2.0", "id": id, "result": result });
        self.send_raw(&msg.to_string());
    }

    fn text_document_position_request(&mut self, method: &str, uri: &str, line: u32, character: u32) -> i64 {
        let id = self.next_id();
        let msg = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": {
                "textDocument": { "uri": uri },
                "position": { "line": line, "character": character }
            }
        });
        self.send_raw(&msg.to_string());
        id
    }
}

fn capabilities() -> serde_json::Value {
    json!({
        "textDocument": {
            "synchronization": { "dynamicRegistration": false, "didSave": true },
            "completion": { "completionItem": { "snippetSupport": false } },
            "hover": { "contentFormat": ["plaintext"] },
            "definition": { "dynamicRegistration": false },
            "references": { "dynamicRegistration": false },
            "publishDiagnostics": { "relatedInformation": false }
        },
        "window": { "workDoneProgress": true }
    })
}
