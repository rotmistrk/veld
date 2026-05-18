//! MCP Bridge — pipes stdin/stdout ↔ Unix socket.
//!
//! Run as a separate process (`veld --mcp-connect`).
//! The MCP client (kiro) talks to this bridge over stdio;
//! the bridge forwards to the TUI's Unix socket.

use std::io::{self, LineWriter};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::thread;
use std::time::Duration;

/// Run the stdio↔socket bridge. Blocks until either side closes.
///
/// Reads `VELD_MCP_SOCKET` env var for the socket path.
/// Validates the value is not empty or an unexpanded template.
///
/// # Errors
/// Returns on I/O failure, missing env var, or invalid socket path.
pub fn run_bridge() -> io::Result<()> {
    let socket_path = std::env::var("VELD_MCP_SOCKET")
        .map_err(|_| io::Error::new(io::ErrorKind::NotFound, "VELD_MCP_SOCKET not set"))?;

    if socket_path.is_empty() || socket_path.starts_with("${") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("VELD_MCP_SOCKET has invalid value: {socket_path:?}"),
        ));
    }

    let socket =
        UnixStream::connect(&socket_path).map_err(|e| io::Error::new(e.kind(), format!("{socket_path}: {e}")))?;

    socket.set_write_timeout(Some(Duration::from_secs(30)))?;

    let mut sock_w = socket.try_clone()?;
    let mut sock_r = socket.try_clone()?;
    let shutdown = socket;

    // stdin → socket
    let t_in = thread::spawn(move || {
        let _ = io::copy(&mut io::stdin().lock(), &mut sock_w);
    });

    // socket → stdout
    let t_out = thread::spawn(move || {
        let mut stdout = LineWriter::new(io::stdout().lock());
        let _ = io::copy(&mut sock_r, &mut stdout);
    });

    // When stdin closes, shut down socket to unblock t_out
    let _ = t_in.join();
    let _ = shutdown.shutdown(Shutdown::Both);
    let _ = t_out.join();

    Ok(())
}
