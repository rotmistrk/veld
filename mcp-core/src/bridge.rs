//! MCP Bridge — pipes stdin/stdout ↔ Unix socket.
//!
//! Run as a separate process (e.g. `veld --mcp-connect`).
//! The MCP client (kiro) talks to this bridge over stdio;
//! the bridge forwards to the TUI's Unix socket.

use std::io;
use std::os::unix::net::UnixStream;
use std::thread;

/// Run the stdio↔socket bridge. Blocks until either side closes.
///
/// # Errors
/// Returns on I/O failure or when either direction closes.
pub fn run_bridge(socket_path: &str) -> io::Result<()> {
    let socket = UnixStream::connect(socket_path)?;
    socket.set_read_timeout(Some(std::time::Duration::from_secs(300)))?;
    socket.set_write_timeout(Some(std::time::Duration::from_secs(30)))?;

    let mut sock_w = socket.try_clone()?;
    let mut sock_r = socket.try_clone()?;
    let shutdown = socket;

    // stdin → socket
    let t_in = thread::spawn(move || {
        let _ = io::copy(&mut io::stdin().lock(), &mut sock_w);
    });

    // socket → stdout
    let t_out = thread::spawn(move || {
        let mut stdout = io::LineWriter::new(io::stdout().lock());
        let _ = io::copy(&mut sock_r, &mut stdout);
    });

    // When stdin closes, shut down socket to unblock the other thread
    let _ = t_in.join();
    let _ = shutdown.shutdown(std::net::Shutdown::Both);
    let _ = t_out.join();

    Ok(())
}
