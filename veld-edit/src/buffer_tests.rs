use crate::buffer::TextBuffer;

#[test]
fn new_buffer_has_one_empty_line() {
    let buf = TextBuffer::new();
    assert_eq!(buf.line_count(), 1);
    assert_eq!(buf.line(0), Some(""));
}

#[test]
fn from_text_splits_lines() {
    let buf = TextBuffer::from_text("hello\nworld\nfoo");
    assert_eq!(buf.line_count(), 3);
    assert_eq!(buf.line(0), Some("hello"));
    assert_eq!(buf.line(1), Some("world"));
    assert_eq!(buf.line(2), Some("foo"));
}

#[test]
fn insert_char_at_position() {
    let mut buf = TextBuffer::from_text("hllo");
    buf.insert_char(0, 1, 'e');
    assert_eq!(buf.line(0), Some("hello"));
}

#[test]
fn delete_char_at_position() {
    let mut buf = TextBuffer::from_text("heello");
    buf.delete_char(0, 2);
    assert_eq!(buf.line(0), Some("hello"));
}

#[test]
fn delete_char_joins_lines() {
    let mut buf = TextBuffer::from_text("hello\nworld");
    buf.delete_char(0, 5);
    assert_eq!(buf.line_count(), 1);
    assert_eq!(buf.line(0), Some("helloworld"));
}

#[test]
fn insert_newline_splits_line() {
    let mut buf = TextBuffer::from_text("helloworld");
    buf.insert_newline(0, 5);
    assert_eq!(buf.line_count(), 2);
    assert_eq!(buf.line(0), Some("hello"));
    assert_eq!(buf.line(1), Some("world"));
}

#[test]
fn line_count_correct() {
    let buf = TextBuffer::from_text("a\nb\nc\nd");
    assert_eq!(buf.line_count(), 4);
}

#[test]
fn contents_round_trips() {
    let text = "hello\nworld\nfoo";
    let buf = TextBuffer::from_text(text);
    assert_eq!(buf.contents(), text);
}
