//! LspClient — manages a single language server process.
//!
//! Spawns the server, creates reader/writer/stderr threads.
//! Reader thread parses Content-Length framed messages and sends them
//! to the main thread via mpsc channel + waker.wake().

use std::io::BufReader;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

use veld_core::waker::Waker;

use crate::framing;
use crate::messages::LspMessage;

/// State of an LSP server connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerState {
    Starting,
    Initializing,
    Ready,
    ShuttingDown,
    Dead,
}

/// A running language server with background I/O threads.
pub struct LspClient {
    write_tx: Sender<Vec<u8>>,
    msg_rx: Receiver<LspMessage>,
    state: ServerState,
    next_id: i64,
    child: Option<Child>,
}

impl LspClient {
    /// Spawn a language server process.
    pub fn spawn(cmd: &str, args: &[String], cwd: &std::path::Path, waker: Arc<dyn Waker>) -> std::io::Result<Self> {
        let mut child = Command::new(cmd)
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let stdin = child.stdin.take().ok_or_else(|| std::io::Error::other("no stdin"))?;
        let stdout = child.stdout.take().ok_or_else(|| std::io::Error::other("no stdout"))?;
        let stderr = child.stderr.take();

        let write_tx = Self::start_writer(stdin);
        let msg_rx = Self::start_reader(stdout, waker);
        if let Some(err) = stderr {
            Self::start_stderr_logger(err);
        }

        Ok(Self {
            write_tx,
            msg_rx,
            state: ServerState::Starting,
            next_id: 1,
            child: Some(child),
        })
    }

    /// Get the next request ID and increment.
    pub fn next_id(&mut self) -> i64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn state(&self) -> ServerState {
        self.state
    }
    pub fn set_state(&mut self, s: ServerState) {
        self.state = s;
    }

    /// Send a raw JSON-RPC message to the server.
    pub fn send_raw(&self, json: &str) {
        let encoded = framing::encode(json);
        let _ = self.write_tx.send(encoded);
    }

    /// Poll for incoming messages (non-blocking).
    pub fn poll(&self) -> Vec<LspMessage> {
        let mut msgs = Vec::new();
        while let Ok(msg) = self.msg_rx.try_recv() {
            msgs.push(msg);
        }
        msgs
    }

    /// Check if the server process is still alive.
    pub fn is_alive(&mut self) -> bool {
        if let Some(child) = &mut self.child {
            matches!(child.try_wait(), Ok(None))
        } else {
            false
        }
    }

    /// Graceful shutdown: send shutdown request, then exit notification.
    pub fn shutdown(&mut self) -> i64 {
        let id = self.next_id();
        let msg = serde_json::json!({
            "jsonrpc": "2.0", "id": id, "method": "shutdown", "params": null
        });
        self.send_raw(&msg.to_string());
        self.state = ServerState::ShuttingDown;
        id
    }

    /// Send exit notification (after shutdown response received).
    pub fn exit(&self) {
        let msg = serde_json::json!({
            "jsonrpc": "2.0", "method": "exit", "params": null
        });
        self.send_raw(&msg.to_string());
    }

    fn start_writer(mut stdin: std::process::ChildStdin) -> Sender<Vec<u8>> {
        use std::io::Write;
        let (tx, rx) = mpsc::channel::<Vec<u8>>();
        thread::spawn(move || {
            while let Ok(data) = rx.recv() {
                if stdin.write_all(&data).is_err() {
                    break;
                }
                let _ = stdin.flush();
            }
        });
        tx
    }

    fn start_reader(stdout: std::process::ChildStdout, waker: Arc<dyn Waker>) -> Receiver<LspMessage> {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            while let Ok(json) = framing::decode(&mut reader) {
                let Some(msg) = Self::parse_message(&json) else {
                    continue;
                };
                if tx.send(msg).is_err() {
                    break;
                }
                waker.wake();
            }
        });
        rx
    }

    fn start_stderr_logger(stderr: std::process::ChildStderr) {
        use std::io::BufRead;
        thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines() {
                match line {
                    Ok(l) => log::warn!("[lsp-stderr] {}", l),
                    Err(_) => break,
                }
            }
        });
    }

    fn parse_message(json: &str) -> Option<LspMessage> {
        let v: serde_json::Value = serde_json::from_str(json).ok()?;
        if let Some(id) = v.get("id").and_then(|i| i.as_i64()) {
            if v.get("method").is_some() {
                // Server request (e.g., window/workDoneProgress/create)
                return Some(LspMessage::ServerRequest {
                    id,
                    method: v["method"].as_str().unwrap_or("").to_owned(),
                    params: v.get("params").cloned().unwrap_or(serde_json::Value::Null),
                });
            }
            if let Some(err) = v.get("error") {
                return Some(LspMessage::Error {
                    id,
                    code: i32::try_from(err.get("code").and_then(|c| c.as_i64()).unwrap_or(0)).unwrap_or(0),
                    message: err.get("message").and_then(|m| m.as_str()).unwrap_or("").to_owned(),
                });
            }
            return Some(LspMessage::Response {
                id,
                result: v.get("result").cloned().unwrap_or(serde_json::Value::Null),
            });
        }
        if let Some(method) = v.get("method").and_then(|m| m.as_str()) {
            return Some(LspMessage::Notification {
                method: method.to_owned(),
                params: v.get("params").cloned().unwrap_or(serde_json::Value::Null),
            });
        }
        None
    }
}

impl Drop for LspClient {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
        }
    }
}
