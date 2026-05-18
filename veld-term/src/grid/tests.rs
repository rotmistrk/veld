//! Tests for TermGrid.

#[cfg(test)]
mod tests {
    use crate::grid::TermGrid;

    #[test]
    fn basic_print() {
        let mut g = TermGrid::new(80, 24, 100);
        g.process(b"Hello");
        let line = g.line(0).expect("line 0");
        let text: String = line.iter().take(5).map(|c| c.ch).collect();
        assert_eq!(text, "Hello");
        assert_eq!(g.cursor(), (5, 0));
    }

    #[test]
    fn newline_moves_cursor() {
        let mut g = TermGrid::new(80, 24, 100);
        g.process(b"A\r\nB");
        assert_eq!(g.cursor(), (1, 1));
        let line1 = g.line(1).expect("line 1");
        assert_eq!(line1[0].ch, 'B');
    }

    #[test]
    fn scroll_up_on_overflow() {
        let mut g = TermGrid::new(80, 3, 100);
        g.process(b"1\r\n2\r\n3\r\n4");
        // Line "1" should be in scrollback
        assert_eq!(g.scrollback_len(), 1);
        let sb = g.scrollback_line(0).expect("scrollback 0");
        assert_eq!(sb[0].ch, '1');
        // Grid should have 2, 3, 4
        assert_eq!(g.line(0).expect("line 0")[0].ch, '2');
        assert_eq!(g.line(2).expect("line 2")[0].ch, '4');
    }

    #[test]
    fn cursor_movement_csi() {
        let mut g = TermGrid::new(80, 24, 100);
        // Move to row 5, col 10 (1-indexed: ESC[5;10H)
        g.process(b"\x1b[5;10H");
        assert_eq!(g.cursor(), (9, 4)); // 0-indexed
    }

    #[test]
    fn erase_line() {
        let mut g = TermGrid::new(80, 24, 100);
        g.process(b"ABCDEF");
        g.process(b"\x1b[4D"); // move left 4
        g.process(b"\x1b[K"); // erase to end of line
        let line = g.line(0).expect("line 0");
        assert_eq!(line[0].ch, 'A');
        assert_eq!(line[1].ch, 'B');
        assert_eq!(line[2].ch, ' '); // erased
    }

    #[test]
    fn resize() {
        let mut g = TermGrid::new(80, 24, 100);
        g.process(b"Hello");
        g.resize(40, 10);
        assert_eq!(g.cols(), 40);
        assert_eq!(g.rows(), 10);
        // Content preserved
        let line = g.line(0).expect("line 0");
        assert_eq!(line[0].ch, 'H');
    }

    #[test]
    fn osc_title() {
        let mut g = TermGrid::new(80, 24, 100);
        g.process(b"\x1b]0;My Title\x07");
        assert_eq!(g.take_title(), Some("My Title".to_owned()));
    }

    #[test]
    fn da1_response() {
        let mut g = TermGrid::new(80, 24, 100);
        g.process(b"\x1b[c");
        let responses = g.drain_responses();
        assert_eq!(responses.len(), 1);
        assert_eq!(responses[0], b"\x1b[?1;2c");
    }
}
