//! Content-Length framing for LSP messages.
//!
//! Encode: `Content-Length: N\r\n\r\n{json}`
//! Decode: read headers until `\r\n\r\n`, parse Content-Length, read N bytes.

use std::io::{self, BufRead, Write};

/// Encode a JSON-RPC message with Content-Length header.
pub fn encode(msg: &str) -> Vec<u8> {
    format!("Content-Length: {}\r\n\r\n{}", msg.len(), msg).into_bytes()
}

/// Decode one Content-Length framed message from a reader.
///
/// # Errors
/// Returns `io::Error` on read failure or malformed framing.
pub fn decode(reader: &mut impl BufRead) -> io::Result<String> {
    let mut content_length = 0usize;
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
            content_length = val
                .trim()
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            found = true;
        }
    }
    if !found {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "missing Content-Length"));
    }
    let mut buf = vec![0u8; content_length];
    reader.read_exact(&mut buf)?;
    String::from_utf8(buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Write a Content-Length framed message.
///
/// # Errors
/// Returns `io::Error` on write failure.
pub fn write_message(writer: &mut impl Write, msg: &str) -> io::Result<()> {
    writer.write_all(&encode(msg))?;
    writer.flush()
}
