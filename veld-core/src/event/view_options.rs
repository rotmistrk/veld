/// Options flags for a View.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ViewOptions {
    focusable: bool,
    preprocess: bool,
    postprocess: bool,
    modal: bool,
}

impl ViewOptions {
    pub fn new(focusable: bool, preprocess: bool, postprocess: bool, modal: bool) -> Self {
        Self {
            focusable,
            preprocess,
            postprocess,
            modal,
        }
    }

    pub fn focusable() -> Self {
        Self {
            focusable: true,
            ..Self::default()
        }
    }

    pub fn is_focusable(&self) -> bool {
        self.focusable
    }

    pub fn preprocess(&self) -> bool {
        self.preprocess
    }

    pub fn postprocess(&self) -> bool {
        self.postprocess
    }

    pub fn modal(&self) -> bool {
        self.modal
    }
}
