//! MCP socket listener — accepts connections and dispatches requests.
//!
//! Runs in a background thread. Each client gets its own handler thread.
//! Read-only tools use the dispatcher directly.
//! Mutations are sent to the main thread via the mutation channel.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::thread;

use crate::dispatcher::McpDispatcher;
use crate::session::McpMutation;
use crate::tool::Tool;

/// Start the MCP server on a Unix socket.
///
/// Returns the socket path. The listener runs in a background thread.
/// Each client connection spawns a handler thread that reads line-delimited
/// JSON-RPC and writes responses.
///
/// # Errors
/// Returns an error if the socket cannot be bound.
pub fn start_listener(
    socket_path: &Path,
    tools: Vec<Box<dyn Tool>>,
    mutation_tx: Sender<McpMutation>,
    server_name: &str,
    server_version: &str,
) -> io::Result<PathBuf> {
    // Clean up stale socket
    if socket_path.exists() {
        let _ = std::fs::remove_file(socket_path);
    }

    let listener = UnixListener::bind(socket_path)?;
    listener.set_nonblocking(false)?;

    let name = server_name.to_owned();
    let version = server_version.to_owned();
    let path = socket_path.to_owned();

    thread::spawn(move || {
        let mut dispatcher = McpDispatcher::new(&name, &version);
        dispatcher.add_tools(tools);
        // Dispatcher is Send but not Sync — share via Arc for multi-client
        let dispatcher = std::sync::Arc::new(dispatcher);

        for stream in listener.incoming() {
            let Ok(stream) = stream else {
                break;
            };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(300)));
            let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(30)));

            let disp = std::sync::Arc::clone(&dispatcher);
            let tx = mutation_tx.clone();

            thread::spawn(move || {
                handle_client(stream, &disp, &tx);
            });
        }
    });

    Ok(path)
}

fn handle_client(
    stream: std::os::unix::net::UnixStream,
    dispatcher: &McpDispatcher,
    _mutation_tx: &Sender<McpMutation>,
) {
    let reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });
    let mut writer = io::BufWriter::new(stream);

    for line in reader.lines() {
        let Ok(line) = line else {
            break;
        };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = dispatcher.dispatch_raw(&line) {
            let _ = writeln!(writer, "{response}");
            let _ = writer.flush();
        }
    }
}

/// Compute a socket path for a session.
pub fn socket_path(session_id: &str) -> PathBuf {
    let dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_owned());
    let dir = PathBuf::from(dir);
    let _ = std::fs::create_dir_all(&dir);
    dir.join(format!("veld-mcp-{session_id}.sock"))
}

/// Clean up a socket file.
pub fn cleanup_socket(path: &Path) {
    let _ = std::fs::remove_file(path);
}
