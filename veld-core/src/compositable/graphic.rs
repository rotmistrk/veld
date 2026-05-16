use std::path::PathBuf;
use std::sync::Arc;

/// Non-text visual content.
#[derive(Clone, Debug)]
pub enum Graphic {
    Rgba {
        width: u32,
        height: u32,
        data: Arc<Vec<u8>>,
    },
    Svg(Arc<String>),
    Sixel(Arc<Vec<u8>>),
    Cached(u64),
    File(PathBuf),
}
