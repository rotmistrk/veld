//! Multi-fd poll — wait for stdin OR wake pipe (or timeout).
//!
//! Replaces `crossterm::event::poll()` with a poll that watches both
//! terminal input and the wake pipe simultaneously.

use std::os::unix::io::RawFd;
use std::time::Duration;

/// Result of polling multiple file descriptors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PollResult {
    /// Terminal input is available on stdin.
    Input,
    /// The wake pipe was signaled (background thread needs attention).
    Wake,
    /// Both input and wake are ready.
    Both,
    /// Timeout expired with no activity.
    Timeout,
}

/// Poll stdin (fd 0) and a wake pipe fd simultaneously.
///
/// Returns which fd(s) are ready, or Timeout if neither fires within `timeout`.
pub fn poll_fds(wake_fd: RawFd, timeout: Duration) -> PollResult {
    let timeout_ms = i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX);

    let mut fds = [
        libc::pollfd {
            fd: 0,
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

    let stdin_ready = fds[0].revents & libc::POLLIN != 0;
    let wake_ready = fds[1].revents & libc::POLLIN != 0;

    match (stdin_ready, wake_ready) {
        (true, true) => PollResult::Both,
        (true, false) => PollResult::Input,
        (false, true) => PollResult::Wake,
        (false, false) => PollResult::Timeout,
    }
}
