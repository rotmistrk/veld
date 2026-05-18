//! Tests for SharedBuffer.

use crate::shared_buffer::SharedBuffer;

#[test]
fn shared_buffer_read_write() {
    let buf = SharedBuffer::from_text("hello\nworld");
    {
        let r = buf.read().unwrap();
        assert_eq!(r.line_count(), 2);
        assert_eq!(r.line(0), Some("hello"));
    }
    {
        let mut w = buf.write().unwrap();
        w.buffer_mut().insert_char(0, 5, '!');
        w.bump_version();
    }
    let r = buf.read().unwrap();
    assert_eq!(r.line(0), Some("hello!"));
    assert_eq!(r.version(), 1);
}

#[test]
fn shared_buffer_multiple_handles() {
    let buf1 = SharedBuffer::from_text("abc");
    let buf2 = buf1.share();
    {
        let mut w = buf1.write().unwrap();
        w.buffer_mut().insert_char(0, 3, 'd');
        w.bump_version();
    }
    // buf2 sees the change
    let r = buf2.read().unwrap();
    assert_eq!(r.line(0), Some("abcd"));
}

#[test]
fn shared_buffer_version_increments() {
    let buf = SharedBuffer::new();
    assert_eq!(buf.version(), 0);
    {
        let mut w = buf.write().unwrap();
        w.bump_version();
    }
    assert_eq!(buf.version(), 1);
    {
        let mut w = buf.write().unwrap();
        w.bump_version();
    }
    assert_eq!(buf.version(), 2);
}
