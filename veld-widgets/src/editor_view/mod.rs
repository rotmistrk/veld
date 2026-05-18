//! EditorView — LeafContent that renders an editor buffer with cursor,
//! selection, gutter, decorations, and wrap support.

mod config;
mod draw;
mod draw_ctx;
mod draw_detail;
mod events;

pub use config::EditorViewConfig;

use veld_edit::command::CommandRegistry;
use veld_edit::editor::Editor;
use veld_edit::highlight::Highlighter;
use veld_edit::keymap::Keymap;
use veld_edit::viewport::Viewport;
use veld_edit::wrap::{NoWrapLayout, WrapLayout};

/// Full-featured editor widget bridging the editor engine and the view tree.
pub struct EditorView {
    editor: Editor,
    keymap: Box<dyn Keymap>,
    commands: Box<dyn CommandRegistry>,
    viewport: Viewport,
    wrap_layout: Box<dyn WrapLayout>,
    highlighter: Option<Box<dyn Highlighter>>,
    gutter_width: u16,
    config: EditorViewConfig,
    command_line_active: bool,
    command_line_input: String,
    command_line_prompt: String,
}

impl EditorView {
    pub fn new(editor: Editor, keymap: Box<dyn Keymap>, commands: Box<dyn CommandRegistry>) -> Self {
        let line_count = editor.buffer().line_count();
        Self {
            editor,
            keymap,
            commands,
            viewport: Viewport::new(80, 24),
            wrap_layout: Box::new(NoWrapLayout::new(line_count)),
            highlighter: None,
            gutter_width: 0,
            config: EditorViewConfig::default(),
            command_line_active: false,
            command_line_input: String::new(),
            command_line_prompt: String::new(),
        }
    }

    pub fn with_highlighter(mut self, hl: Box<dyn Highlighter>) -> Self {
        self.highlighter = Some(hl);
        self
    }

    pub fn with_line_numbers(mut self, show: bool) -> Self {
        self.config = self.config.with_line_numbers(show);
        self
    }

    pub fn with_wrap(mut self, wrap: Box<dyn WrapLayout>) -> Self {
        self.wrap_layout = wrap;
        self
    }

    pub fn with_config(mut self, config: EditorViewConfig) -> Self {
        self.config = config;
        self
    }

    pub fn config(&self) -> &EditorViewConfig {
        &self.config
    }

    pub fn editor(&self) -> &Editor {
        &self.editor
    }

    pub fn editor_mut(&mut self) -> &mut Editor {
        &mut self.editor
    }

    pub fn keymap(&self) -> &dyn Keymap {
        self.keymap.as_ref()
    }

    pub fn mode_name(&self) -> &str {
        self.keymap.mode_name()
    }

    pub fn is_modified(&self) -> bool {
        self.editor.buffer().line_count() > 0 && self.editor.selection().is_none() || self.editor.version() > 0
    }

    fn compute_gutter_width(&self) -> u16 {
        if !self.config.show_line_numbers() {
            return 0;
        }
        let lc = self.editor.buffer().line_count();
        let digits = if lc == 0 {
            1
        } else {
            digit_count(lc)
        };
        digits + 3
    }
}

fn digit_count(n: usize) -> u16 {
    let mut d = 1u16;
    let mut v = 10usize;
    while v <= n {
        d += 1;
        v = v.saturating_mul(10);
    }
    d
}
