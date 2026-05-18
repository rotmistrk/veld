//! PtySession — spawns a PTY process with background reader/writer threads.
//!
//! Uses portable-pty for cross-platform PTY abstraction.
//! Reader thread sends output chunks via mpsc channel.
//! Writer thread receives input chunks via mpsc channel.

use std::io::{Read, Write};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;

use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};

/// A running PTY session with background I/O threads.
pub struct PtySession {
    write_tx: Sender<Vec<u8>>,
    rx: Receiver<Vec<u8>>,
    master: Box<dyn MasterPty + Send>,
}

impl PtySession {
    /// Spawn a command in a new PTY.
    pub fn spawn(cmd: &str, args: &[&str], cwd: &Path, cols: u16, rows: u16) -> std::io::Result<Self> {
        Self::spawn_with_env(cmd, args, cwd, cols, rows, &[])
    }

    /// Spawn a command with additional environment variables.
    pub fn spawn_with_env(
        cmd: &str,
        args: &[&str],
        cwd: &Path,
        cols: u16,
        rows: u16,
        envs: &[(&str, &str)],
    ) -> std::io::Result<Self> {
        let pty_system = native_pty_system();
        let size = PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        };
        let pair = pty_system
            .openpty(size)
            .map_err(|e| std::io::Error::other(e.to_string()))?;

        let mut cmd_builder = CommandBuilder::new(cmd);
        cmd_builder.args(args);
        cmd_builder.cwd(cwd);
        cmd_builder.env("TERM", "xterm-256color");
        for (k, v) in envs {
            cmd_builder.env(k, v);
        }
        pair.slave
            .spawn_command(cmd_builder)
            .map_err(|e| std::io::Error::other(e.to_string()))?;

        let writer = pair
            .master
            .take_writer()
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        let rx = Self::start_reader(&pair.master)?;
        let write_tx = Self::start_writer(writer);

        Ok(Self {
            write_tx,
            rx,
            master: pair.master,
        })
    }

    /// Spawn the user's default shell.
    pub fn spawn_shell(cols: u16, rows: u16) -> std::io::Result<Self> {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
        let cwd = std::env::current_dir().unwrap_or_else(|_| "/".into());
        Self::spawn(&shell, &[], &cwd, cols, rows)
    }

    #[allow(clippy::borrowed_box)]
    fn start_reader(master: &Box<dyn MasterPty + Send>) -> std::io::Result<Receiver<Vec<u8>>> {
        let mut reader = master
            .try_clone_reader()
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        Ok(rx)
    }

    fn start_writer(mut writer: Box<dyn Write + Send>) -> Sender<Vec<u8>> {
        let (tx, rx) = mpsc::channel::<Vec<u8>>();
        thread::spawn(move || {
            while let Ok(data) = rx.recv() {
                if writer.write_all(&data).is_err() {
                    break;
                }
                let _ = writer.flush();
            }
        });
        tx
    }

    /// Drain all available output. Returns None if no data pending.
    pub fn poll(&self) -> Option<Vec<u8>> {
        let mut data = Vec::new();
        while let Ok(chunk) = self.rx.try_recv() {
            data.extend(chunk);
        }
        if data.is_empty() {
            None
        } else {
            Some(data)
        }
    }

    /// Check if the PTY process is still running.
    pub fn is_alive(&self) -> bool {
        !matches!(self.rx.try_recv(), Err(TryRecvError::Disconnected))
    }

    /// Write bytes to the PTY input.
    pub fn write(&self, data: &[u8]) {
        let _ = self.write_tx.send(data.to_vec());
    }

    /// Resize the PTY.
    pub fn resize(&self, cols: u16, rows: u16) {
        let _ = self.master.resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        });
    }
}
