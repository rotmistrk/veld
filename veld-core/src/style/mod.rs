//! Style system — StyleId, GlyphId, resolved Style, Glyph, LineChars.

mod attrs;
mod color;
mod glyph;
mod glyph_id;
mod line_chars;
mod resolved_style;
mod style_id;

pub use attrs::Attrs;
pub use color::Color;
pub use glyph::Glyph;
pub use glyph_id::GlyphId;
pub use line_chars::LineChars;
pub use resolved_style::ResolvedStyle;
pub use style_id::StyleId;
