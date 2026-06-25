//! Coordinate mapping between terminal cells and browser-viewport pixels.
//!
//! We render the page 1:1 — the headless browser viewport is sized to exactly
//! `cols * cell.w` by `rows * cell.h` pixels, so one terminal cell maps to one
//! `cell.w x cell.h` pixel block. That makes click hit-testing exact: the same
//! [`CellSize`] is used to size the screenshot and to map clicks back to pixels.

/// Pixel dimensions of a single terminal cell (the terminal font size), as
/// reported by `ratatui_image`'s `Picker`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellSize {
    pub w: u16,
    pub h: u16,
}

impl CellSize {
    pub fn new(w: u16, h: u16) -> Self {
        // Guard against a terminal reporting a zero font size.
        Self {
            w: w.max(1),
            h: h.max(1),
        }
    }
}

/// Browser viewport pixel size for a page area of `cols` x `rows` cells.
pub fn viewport_pixels(cols: u16, rows: u16, cell: CellSize) -> (u32, u32) {
    (cols as u32 * cell.w as u32, rows as u32 * cell.h as u32)
}

/// Map a cell coordinate (relative to the page area's top-left, in cells) to the
/// pixel at the *centre* of that cell in the screenshot.
pub fn cell_to_pixel(col: u16, row: u16, cell: CellSize) -> (f64, f64) {
    let x = col as f64 * cell.w as f64 + cell.w as f64 / 2.0;
    let y = row as f64 * cell.h as f64 + cell.h as f64 / 2.0;
    (x, y)
}

/// Map a pixel coordinate in the screenshot back to a cell (relative to the page area).
pub fn pixel_to_cell(x: f64, y: f64, cell: CellSize) -> (u16, u16) {
    let col = (x / cell.w as f64).floor().max(0.0) as u16;
    let row = (y / cell.h as f64).floor().max(0.0) as u16;
    (col, row)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CELL: CellSize = CellSize { w: 8, h: 16 };

    #[test]
    fn cell_size_never_zero() {
        let c = CellSize::new(0, 0);
        assert_eq!((c.w, c.h), (1, 1));
    }

    #[test]
    fn viewport_is_cells_times_font() {
        assert_eq!(viewport_pixels(100, 40, CELL), (800, 640));
    }

    #[test]
    fn cell_maps_to_its_pixel_centre() {
        assert_eq!(cell_to_pixel(0, 0, CELL), (4.0, 8.0));
        assert_eq!(cell_to_pixel(10, 5, CELL), (84.0, 88.0));
    }

    #[test]
    fn pixel_maps_back_to_cell() {
        assert_eq!(pixel_to_cell(4.0, 8.0, CELL), (0, 0));
        assert_eq!(pixel_to_cell(84.0, 88.0, CELL), (10, 5));
        // Anywhere inside a cell rounds down to that cell.
        assert_eq!(pixel_to_cell(7.9, 15.9, CELL), (0, 0));
        assert_eq!(pixel_to_cell(8.0, 16.0, CELL), (1, 1));
    }

    #[test]
    fn cell_pixel_roundtrip_lands_in_same_cell() {
        for col in 0u16..50 {
            for row in 0u16..30 {
                let (px, py) = cell_to_pixel(col, row, CELL);
                assert_eq!(pixel_to_cell(px, py, CELL), (col, row));
            }
        }
    }
}
