use crate::compositable::{Fit, Graphic};
use crate::geometry::Point;
use crate::style::{GlyphId, StyleId};

/// Write API for drawing content. Buffer implements this.
/// Handles clipping, wide chars, and smart line connectors internally.
pub trait Drawable: Send {
    /// Set current drawing style (resolved via palette).
    fn set_style(&mut self, id: StyleId);

    /// Print string at position. Clips at boundaries, handles wide chars.
    fn print(&mut self, pos: Point, text: &str);

    /// Put single character at position.
    fn put_char(&mut self, pos: Point, ch: char);

    /// Put a glyph (resolved from GlyphId) at position.
    fn put_glyph(&mut self, pos: Point, glyph_id: GlyphId);

    /// Fill rectangle with character using current style.
    fn fill_rect(&mut self, x: i16, y: i16, w: u16, h: u16, ch: char);

    /// Draw horizontal line with smart connector support.
    fn hline(&mut self, y: i16, x_start: i16, x_end: i16, glyph_id: GlyphId);

    /// Draw vertical line with smart connector support.
    fn vline(&mut self, x: i16, y_start: i16, y_end: i16, glyph_id: GlyphId);

    /// Add a graphic layer at the given position and size.
    fn add_graphic(&mut self, x: u16, y: u16, w: u16, h: u16, fit: Fit, graphic: Graphic);
}
