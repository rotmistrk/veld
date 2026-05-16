/// Physical pixel dimensions of a single text cell (monospaced font).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellMetrics {
    width_px: u16,
    height_px: u16,
}

impl CellMetrics {
    pub fn new(width_px: u16, height_px: u16) -> Self {
        Self { width_px, height_px }
    }

    pub fn width_px(&self) -> u16 {
        self.width_px
    }
    pub fn height_px(&self) -> u16 {
        self.height_px
    }
}

impl Default for CellMetrics {
    fn default() -> Self {
        // Terminal fallback: 1:1 (no pixel info available).
        Self {
            width_px: 1,
            height_px: 1,
        }
    }
}
