use crate::style::{Attrs, Color, ResolvedStyle, StyleId};
use crate::theme::Palette;

/// Predefined color schemes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorMode {
    Dark,
    Light,
}

impl ColorMode {
    pub fn build_palette(self) -> Palette {
        let mut p = Palette::new();
        match self {
            Self::Dark => Self::fill_dark(&mut p),
            Self::Light => Self::fill_light(&mut p),
        }
        p
    }

    fn fill_dark(p: &mut Palette) {
        Self::fill_dark_ui(p);
        Self::fill_dark_editor(p);
    }

    fn fill_light(p: &mut Palette) {
        Self::fill_light_ui(p);
        Self::fill_light_editor(p);
    }

    fn fill_dark_ui(p: &mut Palette) {
        p.set(
            StyleId::DEFAULT,
            ResolvedStyle::new(Color::Ansi(7), Color::Ansi(0), Attrs::default()),
        );
        p.set(
            StyleId::BORDER,
            ResolvedStyle::new(Color::Ansi(8), Color::Ansi(0), Attrs::default()),
        );
        p.set(
            StyleId::BORDER_FOCUSED,
            ResolvedStyle::new(Color::Ansi(15), Color::Ansi(0), Attrs::new().with_bold()),
        );
        p.set(
            StyleId::SELECTION,
            ResolvedStyle::new(Color::Ansi(15), Color::Ansi(4), Attrs::default()),
        );
        p.set(
            StyleId::SCROLLBAR,
            ResolvedStyle::new(Color::Ansi(8), Color::Ansi(0), Attrs::default()),
        );
        p.set(
            StyleId::SCROLLBAR_THUMB,
            ResolvedStyle::new(Color::Ansi(7), Color::Ansi(0), Attrs::default()),
        );
        p.set(
            StyleId::CURSOR,
            ResolvedStyle::new(Color::Ansi(0), Color::Ansi(7), Attrs::default()),
        );
    }

    fn fill_dark_editor(p: &mut Palette) {
        p.set(
            StyleId::CURRENT_LINE,
            ResolvedStyle::new(Color::Ansi(7), Color::Ansi(0), Attrs::default()),
        );
        p.set(
            StyleId::INDENT_GUIDE,
            ResolvedStyle::new(Color::Ansi(8), Color::Ansi(0), Attrs::default()),
        );
        p.set(
            StyleId::RULER,
            ResolvedStyle::new(Color::Ansi(8), Color::Ansi(0), Attrs::default()),
        );
        p.set(
            StyleId::INVISIBLE,
            ResolvedStyle::new(Color::Ansi(8), Color::Ansi(0), Attrs::default()),
        );
        p.set(
            StyleId::LINE_NUMBER,
            ResolvedStyle::new(Color::Ansi(8), Color::Ansi(0), Attrs::default()),
        );
        p.set(
            StyleId::LINE_NUMBER_ACTIVE,
            ResolvedStyle::new(Color::Ansi(15), Color::Ansi(0), Attrs::default()),
        );
    }

    fn fill_light_ui(p: &mut Palette) {
        p.set(
            StyleId::DEFAULT,
            ResolvedStyle::new(Color::Ansi(0), Color::Ansi(15), Attrs::default()),
        );
        p.set(
            StyleId::BORDER,
            ResolvedStyle::new(Color::Ansi(8), Color::Ansi(15), Attrs::default()),
        );
        p.set(
            StyleId::BORDER_FOCUSED,
            ResolvedStyle::new(Color::Ansi(0), Color::Ansi(15), Attrs::new().with_bold()),
        );
        p.set(
            StyleId::SELECTION,
            ResolvedStyle::new(Color::Ansi(0), Color::Ansi(6), Attrs::default()),
        );
        p.set(
            StyleId::SCROLLBAR,
            ResolvedStyle::new(Color::Ansi(7), Color::Ansi(15), Attrs::default()),
        );
        p.set(
            StyleId::SCROLLBAR_THUMB,
            ResolvedStyle::new(Color::Ansi(8), Color::Ansi(15), Attrs::default()),
        );
        p.set(
            StyleId::CURSOR,
            ResolvedStyle::new(Color::Ansi(15), Color::Ansi(0), Attrs::default()),
        );
    }

    fn fill_light_editor(p: &mut Palette) {
        p.set(
            StyleId::CURRENT_LINE,
            ResolvedStyle::new(Color::Ansi(0), Color::Ansi(15), Attrs::default()),
        );
        p.set(
            StyleId::INDENT_GUIDE,
            ResolvedStyle::new(Color::Ansi(7), Color::Ansi(15), Attrs::default()),
        );
        p.set(
            StyleId::RULER,
            ResolvedStyle::new(Color::Ansi(7), Color::Ansi(15), Attrs::default()),
        );
        p.set(
            StyleId::INVISIBLE,
            ResolvedStyle::new(Color::Ansi(7), Color::Ansi(15), Attrs::default()),
        );
        p.set(
            StyleId::LINE_NUMBER,
            ResolvedStyle::new(Color::Ansi(7), Color::Ansi(15), Attrs::default()),
        );
        p.set(
            StyleId::LINE_NUMBER_ACTIVE,
            ResolvedStyle::new(Color::Ansi(0), Color::Ansi(15), Attrs::default()),
        );
    }
}
