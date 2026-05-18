//! Test utilities for Veld integration tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use veld_core::compositable::Compositable;

/// Extract a rectangular region of cells as text lines.
pub fn snapshot(buf: &dyn Compositable, x: u16, y: u16, w: u16, h: u16) -> Vec<String> {
    let cells = buf.cells();
    let stride = buf.width() as usize;
    let mut lines = Vec::with_capacity(h as usize);
    for row in y..y + h {
        let mut line = String::with_capacity(w as usize);
        let mut col = x;
        while col < x + w {
            let idx = (row as usize) * stride + (col as usize);
            if idx >= cells.len() {
                line.push(' ');
                col += 1;
                continue;
            }
            let cell = &cells[idx];
            if cell.width() == 0 {
                // continuation cell — skip
                col += 1;
                continue;
            }
            line.push(cell.ch());
            col += 1;
        }
        lines.push(line);
    }
    lines
}

/// Extract full buffer as text lines.
pub fn snapshot_full(buf: &dyn Compositable) -> Vec<String> {
    snapshot(buf, 0, 0, buf.width(), buf.height())
}

/// Assert a specific row matches expected string.
pub fn assert_row(buf: &dyn Compositable, row: u16, expected: &str) {
    let lines = snapshot(buf, 0, row, buf.width(), 1);
    assert_eq!(lines[0].trim_end(), expected.trim_end(), "row {row} mismatch");
}
