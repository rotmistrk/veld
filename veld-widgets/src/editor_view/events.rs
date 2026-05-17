//! Event handling and LeafContent impl for EditorView.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, KeyCode, ViewOptions};
use veld_core::geometry::Size;
use veld_core::layout::SizeHint;
use veld_core::leaf::LeafContent;
use veld_edit::editor_ops::EditorOps;
use veld_edit::keymap::KeyResult;

use super::EditorView;

/// Default max paste size (1 MB).
const MAX_PASTE_SIZE: usize = 1_048_576;

impl LeafContent for EditorView {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, focused: bool) {
        self.draw_impl(buf, size, focused);
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => {
                if self.command_line_active {
                    return self.handle_command_line_key(key);
                }
                let result = self.keymap.handle_key(key, &mut self.editor, self.commands.as_ref());
                match result {
                    KeyResult::Consumed => HandleResult::Consumed,
                    KeyResult::OpenCommandLine(state) => {
                        self.command_line_active = true;
                        self.command_line_prompt = state.prompt().to_string();
                        self.command_line_input = state.initial_text().to_string();
                        HandleResult::Consumed
                    }
                    KeyResult::Quit | KeyResult::Ignored => HandleResult::Ignored,
                }
            }
            Event::Resize(w, h) => {
                self.viewport.set_size(*w, *h);
                HandleResult::Consumed
            }
            Event::Paste(text) => {
                let truncated: String = text.chars().take(MAX_PASTE_SIZE).collect();
                self.editor.insert_text(&truncated);
                HandleResult::Consumed
            }
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::default()
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}

impl EditorView {
    fn handle_command_line_key(&mut self, key: &veld_core::event::KeyEvent) -> HandleResult {
        match key.code() {
            KeyCode::Esc => {
                self.command_line_active = false;
                self.command_line_input.clear();
                self.command_line_prompt.clear();
            }
            KeyCode::Enter => {
                let cmd = self.command_line_input.clone();
                self.command_line_active = false;
                self.command_line_input.clear();
                self.command_line_prompt.clear();
                let _ = self
                    .keymap
                    .execute_command(&cmd, &mut self.editor, self.commands.as_ref());
            }
            KeyCode::Backspace => {
                self.command_line_input.pop();
            }
            KeyCode::Char(c) => {
                self.command_line_input.push(c);
            }
            _ => {}
        }
        HandleResult::Consumed
    }
}
