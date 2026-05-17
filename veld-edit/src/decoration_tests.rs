//! Tests for Decoration store on Editor.

use crate::decoration::{DecorationKind, TextRange};
use crate::editor::Editor;

#[test]
fn add_and_query_decoration() {
    let mut ed = Editor::new().with_text("hello\nworld");
    let range = TextRange::single_line(0, 0, 5);
    let id = ed.add_decoration(range, DecorationKind::Background);
    let decs = ed.decorations_for_line(0);
    assert_eq!(decs.len(), 1);
    assert_eq!(decs[0].id(), id);
}

#[test]
fn remove_decoration() {
    let mut ed = Editor::new().with_text("hello");
    let range = TextRange::single_line(0, 0, 5);
    let id = ed.add_decoration(range, DecorationKind::Background);
    ed.remove_decoration(id);
    assert!(ed.decorations().is_empty());
}

#[test]
fn clear_by_source() {
    let mut ed = Editor::new().with_text("hello\nworld");
    use crate::decoration::Decoration;
    let r1 = TextRange::single_line(0, 0, 5);
    let r2 = TextRange::single_line(1, 0, 5);
    let d1 = Decoration::new(crate::decoration::DecorationId(0), r1, DecorationKind::Background).with_source("lsp");
    let d2 = Decoration::new(crate::decoration::DecorationId(0), r2, DecorationKind::Background).with_source("lint");
    ed.add_decoration_full(d1);
    ed.add_decoration_full(d2);
    ed.clear_decorations_by_source("lsp");
    assert_eq!(ed.decorations().len(), 1);
    assert_eq!(ed.decorations()[0].source(), "lint");
}
