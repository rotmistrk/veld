use crate::geometry::Size;

use super::CellMetrics;

/// Display information provided by the backend.
#[derive(Clone, Copy, Debug)]
pub struct DisplayInfo {
    /// Window/terminal size in cells.
    cells: Size,
    /// Pixel dimensions of one cell.
    cell_metrics: CellMetrics,
    /// Logical DPI (96 = standard, 192 = retina/HiDPI).
    dpi: u16,
}

impl DisplayInfo {
    pub fn new(cells: Size, cell_metrics: CellMetrics, dpi: u16) -> Self {
        Self {
            cells,
            cell_metrics,
            dpi,
        }
    }

    pub fn cells(&self) -> Size {
        self.cells
    }
    pub fn cell_metrics(&self) -> CellMetrics {
        self.cell_metrics
    }
    pub fn dpi(&self) -> u16 {
        self.dpi
    }
}
