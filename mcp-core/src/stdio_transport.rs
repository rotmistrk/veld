//! StdioTransport — MCP transport over stdin/stdout with Content-Length framing.

use std::io::{self, BufRead, BufReader, Read, Write};

use crate::transport::Transport;

/// Stdio transport using Content-Length header framing (LSP-style).
pub struct StdioTransport {
    reader: BufReader<Box<dyn Read + Send>>,
    writer: Box<dyn Write + Send>,
}

impl StdioTransport {
    /// Create a transport over real stdin/stdout.
    pub fn new() -> Self {
        Self {
            reader: BufReader::new(Box::new(io::stdin())),
            writer: Box::new(io::stdout()),
        }
    }

    /// Create from arbitrary reader/writer (for testing).
    pub fn from_parts(reader: Box<dyn Read + Send>, writer: Box<dyn Write + Send>) -> Self {
        Self {
            reader: BufReader::new(reader),
            writer,
        }
    }
}

impl Default for StdioTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport for StdioTransport {
    fn read_message(&mut self) -> io::Result<String> {
        let len = read_content_length(&mut self.reader)?;
        let mut buf = vec![0u8; len];
        self.reader.read_exact(&mut buf)?;
        String::from_utf8(buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    fn write_message(&mut self, msg: &str) -> io::Result<()> {
        write!(self.writer, "Content-Length: {}\r\n\r\n{}", msg.len(), msg)?;
        self.writer.flush()
    }

    fn close(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn read_content_length(reader: &mut impl BufRead) -> io::Result<usize> {
    let mut len = 0usize;
    let mut found = false;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "EOF"));
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some(val) = trimmed.strip_prefix("Content-Length:") {
            len = val
                .trim()
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            found = true;
        }
    }
    if !found {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "missing Content-Length"));
    }
    Ok(len)
}
