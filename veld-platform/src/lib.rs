//! veld-platform — unsafe platform interop, isolated and auditable.
//!
//! This is the ONLY crate in the veld workspace that may contain `unsafe`.
//! All unsafe code is confined here so the rest of the workspace stays safe.
//!
//! Provides:
//! - PipeWaker: pipe-fd based waker for terminal backends
//! - poll_fds(): multi-fd poll (stdin + wake pipe)
//! - Future: X11/Wayland/AppKit waker implementations

pub mod pipe_waker;
pub mod poll;
