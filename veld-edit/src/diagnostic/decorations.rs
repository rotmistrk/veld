//! DiagnosticDecorations — converts diagnostics into visual decorations.

use crate::decoration::{Decoration, DecorationId, DecorationKind, TextRange, UnderlineStyle};
use crate::diagnostic::{DiagnosticSet, Severity};
use veld_core::style::StyleId;

/// StyleIds for diagnostic rendering (app allocates these).
pub const STYLE_ERROR: StyleId = StyleId(20);
/// Warning diagnostic style.
pub const STYLE_WARNING: StyleId = StyleId(21);
/// Info diagnostic style.
pub const STYLE_INFO: StyleId = StyleId(22);
/// Hint diagnostic style.
pub const STYLE_HINT: StyleId = StyleId(23);

/// Convert a DiagnosticSet into decorations for the editor.
pub fn decorations_from_diagnostics(set: &DiagnosticSet, id_base: u64) -> Vec<Decoration> {
    let mut result = Vec::new();
    for (i, diag) in set.all().iter().enumerate() {
        let id = DecorationId(id_base + i as u64);
        let style = style_for_severity(diag.severity());
        let underline = underline_for_severity(diag.severity());
        // Underline decoration
        let dec = Decoration::new(id, *diag.range(), DecorationKind::Underline(underline))
            .with_style(style)
            .with_source("diagnostics");
        result.push(dec);
        // Gutter marker (one per line)
        let gutter_id = DecorationId(id_base + set.all().len() as u64 + i as u64);
        let line_range = TextRange::single_line(diag.range().start_line(), 0, 0);
        let gutter = Decoration::new(
            gutter_id,
            line_range,
            DecorationKind::GutterIcon(gutter_icon(diag.severity())),
        )
        .with_style(style)
        .with_source("diagnostics");
        result.push(gutter);
    }
    result
}

fn style_for_severity(s: Severity) -> StyleId {
    match s {
        Severity::Error => STYLE_ERROR,
        Severity::Warning => STYLE_WARNING,
        Severity::Info => STYLE_INFO,
        Severity::Hint => STYLE_HINT,
    }
}

fn underline_for_severity(s: Severity) -> UnderlineStyle {
    match s {
        Severity::Error => UnderlineStyle::Squiggly,
        Severity::Warning => UnderlineStyle::Squiggly,
        Severity::Info => UnderlineStyle::Solid,
        Severity::Hint => UnderlineStyle::Dotted,
    }
}

fn gutter_icon(s: Severity) -> u16 {
    match s {
        Severity::Error => 0,
        Severity::Warning => 1,
        Severity::Info => 2,
        Severity::Hint => 3,
    }
}
