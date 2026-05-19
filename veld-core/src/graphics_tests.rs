//! Tests for graphic layer storage and compositing metadata.

use std::sync::Arc;

use crate::buffer::Buffer;
use crate::compositable::{Compositable, Fit, Graphic};
use crate::drawable::Drawable;
use crate::geometry::Rect;
use crate::theme::BasicTheme;

fn make_buf(w: u16, h: u16) -> Buffer {
    Buffer::new(w, h, Arc::new(BasicTheme::default()))
}

/// Buffer stores graphic layers added via add_graphic.
#[test]
fn buffer_stores_graphic_layers() {
    let mut buf = make_buf(20, 10);
    assert!(buf.graphics().is_empty());

    buf.add_graphic(2, 1, 8, 4, Fit::Contain, Graphic::Cached(42));

    assert_eq!(buf.graphics().len(), 1);
    assert_eq!(buf.graphics()[0].rect(), Rect::new(2, 1, 8, 4));
    assert_eq!(buf.graphics()[0].fit(), Fit::Contain);
}

/// Multiple graphic layers.
#[test]
fn multiple_graphics() {
    let mut buf = make_buf(40, 20);

    buf.add_graphic(0, 0, 10, 5, Fit::Fill, Graphic::Cached(1));
    buf.add_graphic(5, 3, 15, 8, Fit::Cover, Graphic::Cached(2));

    assert_eq!(buf.graphics().len(), 2);
    assert_eq!(buf.graphics()[0].fit(), Fit::Fill);
    assert_eq!(buf.graphics()[1].fit(), Fit::Cover);
}

/// Graphic with RGBA data.
#[test]
fn graphic_layer_rgba() {
    let mut buf = make_buf(30, 15);

    buf.add_graphic(
        0,
        0,
        20,
        10,
        Fit::None,
        Graphic::Rgba {
            width: 160,
            height: 80,
            data: Arc::new(vec![0u8; 160 * 80 * 4]),
        },
    );

    let g = &buf.graphics()[0];
    assert_eq!(g.rect(), Rect::new(0, 0, 20, 10));
}

/// Graphics survive alongside text content.
#[test]
fn graphics_coexist_with_text() {
    let mut buf = make_buf(20, 5);
    buf.print(crate::geometry::Point::new(1, 1), "Hello");
    buf.add_graphic(0, 0, 20, 5, Fit::Fill, Graphic::Cached(99));

    assert_eq!(buf.cells()[21].ch(), 'H');
    assert_eq!(buf.graphics().len(), 1);
}
