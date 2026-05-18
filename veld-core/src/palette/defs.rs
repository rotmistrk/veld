//! Palette struct definitions — nested style groups.

use super::palette_style::PaletteStyle;
use crate::style::Color;

/// Top-level palette with all style groups.
#[derive(Clone, Debug)]
pub struct Palette {
    pub base: BasePalette,
    pub interactive: InteractivePalette,
    pub chrome: ChromePalette,
    pub popup: PopupPalette,
    pub state: StatePalette,
}

#[derive(Clone, Debug)]
pub struct BasePalette {
    pub text: PaletteStyle,
    pub dim: PaletteStyle,
    pub bright: PaletteStyle,
    pub border: PaletteStyle,
    pub separator: PaletteStyle,
    pub tree_dir: PaletteStyle,
}

#[derive(Clone, Debug)]
pub struct InteractivePalette {
    pub cursor_focused: PaletteStyle,
    pub cursor_unfocused: PaletteStyle,
    pub input_cursor: PaletteStyle,
    pub edit_overlay: PaletteStyle,
    pub edit_selection: PaletteStyle,
    pub search_match: PaletteStyle,
    pub visual_selection: PaletteStyle,
    pub disabled: PaletteStyle,
}

#[derive(Clone, Debug)]
pub struct ChromePalette {
    pub bar: PaletteStyle,
    pub tab_focused: PaletteStyle,
    pub tab_focused_arrow: PaletteStyle,
    pub tab_focused_badge: PaletteStyle,
    pub tab_active: PaletteStyle,
    pub tab_active_arrow: PaletteStyle,
    pub tab_active_badge: PaletteStyle,
    pub status_bar: PaletteStyle,
    pub scrollbar_track: PaletteStyle,
    pub scrollbar_thumb: PaletteStyle,
}

#[derive(Clone, Debug)]
pub struct PopupPalette {
    pub background: PaletteStyle,
    pub border: PaletteStyle,
    pub selected: PaletteStyle,
    pub table_header: PaletteStyle,
}

#[derive(Clone, Debug)]
pub struct StatePalette {
    pub error: PaletteStyle,
    pub warning: PaletteStyle,
    pub info: PaletteStyle,
    pub success: PaletteStyle,
    pub hint: PaletteStyle,
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            base: BasePalette::dark(),
            interactive: InteractivePalette::dark(),
            chrome: ChromePalette::dark(),
            popup: PopupPalette::dark(),
            state: StatePalette::dark(),
        }
    }
}

impl BasePalette {
    fn dark() -> Self {
        Self {
            text: PaletteStyle::new(Some(Color::White), Some(Color::Black), None),
            dim: PaletteStyle::fg(Color::DarkGray),
            bright: PaletteStyle::fg(Color::White),
            border: PaletteStyle::fg(Color::DarkGray),
            separator: PaletteStyle::fg(Color::DarkGray),
            tree_dir: PaletteStyle::fg(Color::Cyan),
        }
    }
}

impl InteractivePalette {
    fn dark() -> Self {
        Self {
            cursor_focused: PaletteStyle::bg(Color::DarkGray),
            cursor_unfocused: PaletteStyle::bg(Color::Indexed(236)),
            input_cursor: PaletteStyle::new(Some(Color::Black), Some(Color::White), None),
            edit_overlay: PaletteStyle::bg(Color::Indexed(235)),
            edit_selection: PaletteStyle::bg(Color::Indexed(24)),
            search_match: PaletteStyle::bg(Color::Indexed(94)),
            visual_selection: PaletteStyle::bg(Color::Indexed(24)),
            disabled: PaletteStyle::fg(Color::DarkGray),
        }
    }
}

impl ChromePalette {
    fn dark() -> Self {
        let bar = PaletteStyle::new(Some(Color::White), Some(Color::Indexed(236)), None);
        Self {
            bar,
            tab_focused: PaletteStyle::new(Some(Color::White), Some(Color::Black), None),
            tab_focused_arrow: PaletteStyle::fg(Color::Black),
            tab_focused_badge: PaletteStyle::fg(Color::Yellow),
            tab_active: PaletteStyle::new(Some(Color::Gray), Some(Color::Indexed(236)), None),
            tab_active_arrow: PaletteStyle::fg(Color::Indexed(236)),
            tab_active_badge: PaletteStyle::fg(Color::DarkGray),
            status_bar: bar,
            scrollbar_track: PaletteStyle::fg(Color::Indexed(236)),
            scrollbar_thumb: PaletteStyle::fg(Color::DarkGray),
        }
    }
}

impl PopupPalette {
    fn dark() -> Self {
        Self {
            background: PaletteStyle::new(Some(Color::White), Some(Color::Indexed(235)), None),
            border: PaletteStyle::fg(Color::DarkGray),
            selected: PaletteStyle::bg(Color::Indexed(24)),
            table_header: PaletteStyle::fg(Color::Cyan),
        }
    }
}

impl StatePalette {
    fn dark() -> Self {
        Self {
            error: PaletteStyle::fg(Color::Red),
            warning: PaletteStyle::fg(Color::Yellow),
            info: PaletteStyle::fg(Color::Blue),
            success: PaletteStyle::fg(Color::Green),
            hint: PaletteStyle::fg(Color::DarkGray),
        }
    }
}
