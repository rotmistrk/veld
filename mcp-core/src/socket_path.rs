//! Socket path computation — unique per project root.
//!
//! Formula: `$XDG_RUNTIME_DIR/veld-{hash}.sock`
//! where hash = first 8 hex chars of SHA256(canonical root path).

use std::path::{Path, PathBuf};

/// Compute the Unix socket path for a project root.
pub fn socket_path(root: &Path) -> PathBuf {
    let dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_owned());
    let hash = hash_path(root);
    PathBuf::from(dir).join(format!("veld-{hash}.sock"))
}

fn hash_path(path: &Path) -> String {
    // Simple FNV-1a hash (no external dep needed for 8 hex chars)
    let bytes = path.to_string_lossy();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")[..8].to_owned()
}

/// Set the VELD_MCP_SOCKET environment variable for child processes.
pub fn set_socket_env(path: &Path) {
    std::env::set_var("VELD_MCP_SOCKET", path.to_string_lossy().as_ref());
}

/// Clean up a socket file on shutdown.
pub fn cleanup(path: &Path) {
    let _ = std::fs::remove_file(path);
}
