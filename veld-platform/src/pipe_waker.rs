//! PipeWaker — wake the event loop from any thread via a pipe file descriptor.
//!
//! Creates a pipe pair. The read-end is polled by the event loop alongside stdin.
//! The write-end is wrapped in PipeWaker (Clone + Send + Sync) and handed to
//! background threads (MCP, LSP, file watchers).
//!
//! Calling `wake()` writes a single byte to the pipe, which unblocks `poll()`.

use std::os::unix::io::RawFd;
use std::sync::Arc;

/// The write-end of a wake pipe. Clone + Send + Sync.
/// Background threads call `wake()` to unblock the event loop.
#[derive(Clone)]
pub struct PipeWaker {
    write_fd: Arc<WakeFd>,
}

/// The read-end of a wake pipe. Owned by the event loop.
/// Pass `read_fd()` to `poll::poll_fds()`.
pub struct WakePipeRead {
    fd: RawFd,
}

struct WakeFd(RawFd);

impl Drop for WakeFd {
    fn drop(&mut self) {
        // SAFETY: closing a file descriptor we own.
        unsafe {
            libc::close(self.0);
        }
    }
}

impl Drop for WakePipeRead {
    fn drop(&mut self) {
        // SAFETY: closing a file descriptor we own.
        unsafe {
            libc::close(self.fd);
        }
    }
}

// SAFETY: the fd is only written to (single byte), which is atomic on pipes.
unsafe impl Send for WakeFd {}
unsafe impl Sync for WakeFd {}

/// Create a wake pipe pair: (read_end for event loop, waker for background threads).
///
/// # Panics
/// Panics if `pipe()` fails (should never happen on a healthy system).
pub fn create_pipe() -> (WakePipeRead, PipeWaker) {
    let mut fds = [0i32; 2];
    // SAFETY: pipe() is a standard POSIX call.
    let ret = unsafe { libc::pipe(fds.as_mut_ptr()) };
    assert!(ret == 0, "pipe() failed");

    // Set read-end non-blocking so drain never blocks.
    // SAFETY: fcntl on a valid fd we just created.
    unsafe {
        let flags = libc::fcntl(fds[0], libc::F_GETFL);
        libc::fcntl(fds[0], libc::F_SETFL, flags | libc::O_NONBLOCK);
    }

    let read = WakePipeRead { fd: fds[0] };
    let waker = PipeWaker {
        write_fd: Arc::new(WakeFd(fds[1])),
    };
    (read, waker)
}

impl PipeWaker {
    /// Wake the event loop. Safe to call from any thread, any number of times.
    pub fn wake(&self) {
        // SAFETY: writing a single byte to a pipe is atomic and signal-safe.
        unsafe {
            libc::write(self.write_fd.0, b"W".as_ptr().cast(), 1);
        }
    }
}

impl veld_core::waker::Waker for PipeWaker {
    fn wake(&self) {
        self.wake();
    }
}

impl WakePipeRead {
    /// The raw fd for use with `poll::poll_fds()`.
    pub fn fd(&self) -> RawFd {
        self.fd
    }

    /// Drain all pending wake bytes (call after poll returns).
    pub fn drain(&self) {
        let mut buf = [0u8; 64];
        // SAFETY: reading from our non-blocking pipe fd.
        unsafe { while libc::read(self.fd, buf.as_mut_ptr().cast(), buf.len()) > 0 {} }
    }
}
