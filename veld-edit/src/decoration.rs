//! Decorations — visual annotations on text ranges.

use veld_core::style::StyleId;

/// Unique identifier for a decoration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DecorationId(pub u64);

/// A range of text in the buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextRange {
    start_line: usize,
    start_col: usize,
    end_line: usize,
    end_col: usize,
}

impl TextRange {
    /// Create a new text range.
    pub fn new(start_line: usize, start_col: usize, end_line: usize, end_col: usize) -> Self {
        Self {
            start_line,
            start_col,
            end_line,
            end_col,
        }
    }

    pub fn start_line(&self) -> usize {
        self.start_line
    }

    pub fn start_col(&self) -> usize {
        self.start_col
    }

    pub fn end_line(&self) -> usize {
        self.end_line
    }

    pub fn end_col(&self) -> usize {
        self.end_col
    }

    /// True if the range covers zero characters.
    pub fn is_empty(&self) -> bool {
        self.start_line == self.end_line && self.start_col == self.end_col
    }

    /// Convenience for a range within a single line.
    pub fn single_line(line: usize, start_col: usize, end_col: usize) -> Self {
        Self {
            start_line: line,
            start_col,
            end_line: line,
            end_col,
        }
    }
}

/// Underline rendering style.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnderlineStyle {
    Solid,
    Squiggly,
    Dotted,
    Dashed,
}

/// The kind of visual decoration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecorationKind {
    /// Highlight background of the text range.
    Background,
    /// Underline with the given style.
    Underline(UnderlineStyle),
    /// Icon in the gutter (glyph id value).
    GutterIcon(u16),
    /// Inline virtual text (not part of the buffer).
    InlineText(String),
    /// Highlight the entire line background.
    LineBackground,
    /// Bracket match highlight.
    BracketMatch,
}

/// A visual annotation attached to a text range.
#[derive(Clone, Debug)]
pub struct Decoration {
    id: DecorationId,
    range: TextRange,
    kind: DecorationKind,
    style: Option<StyleId>,
    priority: i16,
    source: String,
}

impl Decoration {
    /// Create a new decoration with default priority and no style.
    pub fn new(id: DecorationId, range: TextRange, kind: DecorationKind) -> Self {
        Self {
            id,
            range,
            kind,
            style: None,
            priority: 0,
            source: String::new(),
        }
    }

    /// Set the style for this decoration.
    pub fn with_style(mut self, style: StyleId) -> Self {
        self.style = Some(style);
        self
    }

    /// Set the rendering priority.
    pub fn with_priority(mut self, priority: i16) -> Self {
        self.priority = priority;
        self
    }

    /// Set the source identifier (e.g. plugin name).
    pub fn with_source(mut self, source: &str) -> Self {
        self.source = source.to_owned();
        self
    }

    pub fn id(&self) -> DecorationId {
        self.id
    }

    pub fn range(&self) -> &TextRange {
        &self.range
    }

    pub fn kind(&self) -> &DecorationKind {
        &self.kind
    }

    pub fn style(&self) -> Option<StyleId> {
        self.style
    }

    pub fn priority(&self) -> i16 {
        self.priority
    }

    pub fn source(&self) -> &str {
        &self.source
    }
}
