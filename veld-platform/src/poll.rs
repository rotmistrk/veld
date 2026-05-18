//! Multi-fd poll — wait for input OR wake pipe (or timeout).
//!
//! Used by all backends that have a pollable input fd:
//! - Terminal: input_fd = 0 (stdin)
//! - X11:     input_fd = XConnectionNumber(display)
//! - Wayland: input_fd = wl_display_get_fd(display)
//!
//! macOS AppKit does NOT use this — it has CFRunLoop which is not fd-based.
//! A macOS backend would implement Backend::poll_event() using
//! CFRunLoopRunInMode() + CFRunLoopWakeUp() instead.

use std::os::unix::io::RawFd;
use std::time::Duration;

/// Result of polling multiple file descriptors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PollResult {
    /// Input is available on the input fd.
    Input,
    /// The wake pipe was signaled (background thread needs attention).
    Wake,
    /// Both input and wake are ready.
    Both,
    /// Timeout expired with no activity.
    Timeout,
}

/// Poll an input fd and a wake pipe fd simultaneously.
///
/// # Arguments
/// - `input_fd` — the fd to watch for input:
///   - Terminal backend: `0` (stdin)
///   - X11 backend: `XConnectionNumber(display)` (X11 connection socket)
///   - Wayland backend: `wl_display_get_fd(display)` (Wayland connection socket)
/// - `wake_fd` — read-end of the wake pipe (from `create_pipe()`)
/// - `timeout` — maximum time to wait
///
/// Returns which fd(s) are ready, or Timeout if neither fires.
pub fn poll_fds(input_fd: RawFd, wake_fd: RawFd, timeout: Duration) -> PollResult {
    let timeout_ms = i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX);

    let mut fds = [
        libc::pollfd {
            fd: input_fd,
            events: libc::POLLIN,
            revents: 0,
        },
        libc::pollfd {
            fd: wake_fd,
            events: libc::POLLIN,
            revents: 0,
        },
    ];

    // SAFETY: poll() on valid fds with a bounded timeout.
    let ret = unsafe { libc::poll(fds.as_mut_ptr(), 2, timeout_ms) };

    if ret <= 0 {
        return PollResult::Timeout;
    }

    let input_ready = fds[0].revents & libc::POLLIN != 0;
    let wake_ready = fds[1].revents & libc::POLLIN != 0;

    match (input_ready, wake_ready) {
        (true, true) => PollResult::Both,
        (true, false) => PollResult::Input,
        (false, true) => PollResult::Wake,
        (false, false) => PollResult::Timeout,
    }
}
