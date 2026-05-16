//! Tests for graphic layer storage and compositing metadata.

use std::sync::Arc;

use crate::buffer::Buffer;
use crate::compositable::{Compositable, Fit, Graphic, GraphicLayer};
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

    let layer = GraphicLayer::new(
        Rect::new(2, 1, 8, 4),
        Rect::new(2, 1, 8, 4),
        Graphic::Cached(42),
        0,
        255,
        Fit::Contain,
    );
    buf.add_graphic(layer);

    assert_eq!(buf.graphics().len(), 1);
    assert_eq!(buf.graphics()[0].rect(), Rect::new(2, 1, 8, 4));
    assert_eq!(buf.graphics()[0].z_order(), 0);
    assert_eq!(buf.graphics()[0].opacity(), 255);
    assert_eq!(buf.graphics()[0].fit(), Fit::Contain);
}

/// Multiple graphic layers with different z-orders.
#[test]
fn multiple_graphics_different_z_orders() {
    let mut buf = make_buf(40, 20);

    buf.add_graphic(GraphicLayer::new(
        Rect::new(0, 0, 10, 5),
        Rect::new(0, 0, 10, 5),
        Graphic::Cached(1),
        -1,
        200,
        Fit::Fill,
    ));
    buf.add_graphic(GraphicLayer::new(
        Rect::new(5, 3, 15, 8),
        Rect::new(5, 3, 15, 8),
        Graphic::Cached(2),
        1,
        128,
        Fit::Cover,
    ));

    assert_eq!(buf.graphics().len(), 2);
    assert_eq!(buf.graphics()[0].z_order(), -1);
    assert_eq!(buf.graphics()[1].z_order(), 1);
}

/// Graphic layer with clipped region (smaller than rect).
#[test]
fn graphic_layer_with_clip() {
    let mut buf = make_buf(30, 15);

    let layer = GraphicLayer::new(
        Rect::new(0, 0, 20, 10), // full rect
        Rect::new(2, 1, 16, 8),  // clipped (parent bounds intersection)
        Graphic::Rgba {
            width: 160,
            height: 80,
            data: Arc::new(vec![0u8; 160 * 80 * 4]),
        },
        0,
        255,
        Fit::None,
    );
    buf.add_graphic(layer);

    let g = &buf.graphics()[0];
    assert_eq!(g.rect(), Rect::new(0, 0, 20, 10));
    assert_eq!(g.clip(), Rect::new(2, 1, 16, 8));
}

/// Graphics survive alongside text content.
#[test]
fn graphics_coexist_with_text() {
    let mut buf = make_buf(20, 5);
    buf.print(crate::geometry::Point::new(1, 1), "Hello");
    buf.add_graphic(GraphicLayer::new(
        Rect::new(0, 0, 20, 5),
        Rect::new(0, 0, 20, 5),
        Graphic::Cached(99),
        -1,
        255,
        Fit::Fill,
    ));

    // Text is in cells
    assert_eq!(buf.cells()[21].ch(), 'H');
    // Graphic is stored
    assert_eq!(buf.graphics().len(), 1);
}
