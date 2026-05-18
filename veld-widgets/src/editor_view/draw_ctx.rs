//! Drawing context shared across EditorView draw helpers.

use veld_core::drawable::Drawable;

/// Groups common parameters passed through EditorView draw methods.
pub(super) struct DrawCtx<'a> {
    buf: &'a mut dyn Drawable,
    text_width: u16,
    focused: bool,
}

impl<'a> DrawCtx<'a> {
    pub(super) fn new(buf: &'a mut dyn Drawable, text_width: u16, focused: bool) -> Self {
        Self {
            buf,
            text_width,
            focused,
        }
    }

    pub(super) fn buf(&mut self) -> &mut dyn Drawable {
        self.buf
    }

    pub(super) fn text_width(&self) -> u16 {
        self.text_width
    }

    pub(super) fn focused(&self) -> bool {
        self.focused
    }
}
