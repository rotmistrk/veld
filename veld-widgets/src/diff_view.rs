//! DiffView — LeafContent rendering unified diff with hunk navigation.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use veld_edit::diff::{DiffLine, DiffModel};

use crate::sat_u16;

use crate::diff_styles::DiffStyles;

/// Unified diff view with colored lines, hunk navigation.
pub struct DiffView {
    model: DiffModel,
    styles: DiffStyles,
    scroll: usize,
}

impl DiffView {
    pub fn new(model: DiffModel) -> Self {
        Self {
            model,
            styles: DiffStyles::default(),
            scroll: 0,
        }
    }

    pub fn with_styles(mut self, styles: DiffStyles) -> Self {
        self.styles = styles;
        self
    }

    pub fn model(&self) -> &DiffModel {
        &self.model
    }
    pub fn model_mut(&mut self) -> &mut DiffModel {
        &mut self.model
    }
    pub fn next_hunk(&mut self) {
        self.model.next_hunk();
    }
    pub fn prev_hunk(&mut self) {
        self.model.prev_hunk();
    }

    pub fn accept_current(&mut self) -> bool {
        self.model.accept_hunk(self.model.current_hunk()).is_some()
    }

    pub fn reject_current(&mut self) -> bool {
        self.model.reject_hunk(self.model.current_hunk()).is_some()
    }

    fn display_lines(&self) -> Vec<DisplayLine> {
        let mut lines = Vec::new();
        for (hi, hunk) in self.model.hunks().iter().enumerate() {
            let is_current = hi == self.model.current_hunk();
            lines.push(DisplayLine::HunkHeader(hi, is_current));
            for dl in hunk.lines() {
                lines.push(DisplayLine::Diff(dl.clone()));
            }
        }
        if lines.is_empty() {
            lines.push(DisplayLine::Empty);
        }
        lines
    }
}

enum DisplayLine {
    HunkHeader(usize, bool),
    Diff(DiffLine),
    Empty,
}

impl LeafContent for DiffView {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        let lines = self.display_lines();
        let h = size.h() as usize;
        let w = size.w() as usize;
        for row in 0..h {
            let li = self.scroll + row;
            if li >= lines.len() {
                break;
            }
            let (text, style) = match &lines[li] {
                DisplayLine::HunkHeader(idx, current) => {
                    let hunk = &self.model.hunks()[*idx];
                    let hdr = format!(
                        "@@ -{},{} +{},{} @@",
                        hunk.old_start() + 1,
                        hunk.old_count(),
                        hunk.new_start() + 1,
                        hunk.new_count()
                    );
                    let s = if *current {
                        self.styles.current_hunk()
                    } else {
                        self.styles.hunk_header()
                    };
                    (hdr, s)
                }
                DisplayLine::Diff(dl) => match dl {
                    DiffLine::Added(s) => (format!("+{s}"), self.styles.added()),
                    DiffLine::Removed(s) => (format!("-{s}"), self.styles.removed()),
                    DiffLine::Context(s) => (format!(" {s}"), self.styles.context()),
                },
                DisplayLine::Empty => ("No differences".to_string(), StyleId::DEFAULT),
            };
            buf.set_style(style);
            let display: String = text.chars().take(w).collect();
            buf.print(Point::new(0, sat_u16(row)), &display);
        }
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => match key.code() {
                KeyCode::Char('j') | KeyCode::Down => {
                    self.scroll += 1;
                    HandleResult::Consumed
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    self.scroll = self.scroll.saturating_sub(1);
                    HandleResult::Consumed
                }
                KeyCode::Char(']') | KeyCode::Char('n') => {
                    self.next_hunk();
                    HandleResult::Consumed
                }
                KeyCode::Char('[') | KeyCode::Char('p') => {
                    self.prev_hunk();
                    HandleResult::Consumed
                }
                KeyCode::Char('a') => {
                    self.accept_current();
                    HandleResult::Consumed
                }
                KeyCode::Char('r') => {
                    self.reject_current();
                    HandleResult::Consumed
                }
                _ => HandleResult::Ignored,
            },
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::new(
            Size::new(20, 5),
            Size::new(u16::MAX, u16::MAX),
            None,
            Stretch::new(1, 1),
        )
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
