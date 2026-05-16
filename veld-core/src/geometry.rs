//! Geometry primitives — value types.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    pub w: u16,
    pub h: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub x: u16,
    pub y: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub origin: Point,
    pub size: Size,
}

impl Rect {
    pub fn new(x: u16, y: u16, w: u16, h: u16) -> Self {
        Self {
            origin: Point { x, y },
            size: Size { w, h },
        }
    }

    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.origin.x
            && p.y >= self.origin.y
            && p.x < self.origin.x + self.size.w
            && p.y < self.origin.y + self.size.h
    }

    pub fn intersect(&self, other: Rect) -> Option<Rect> {
        let x1 = self.origin.x.max(other.origin.x);
        let y1 = self.origin.y.max(other.origin.y);
        let x2 = (self.origin.x + self.size.w).min(other.origin.x + other.size.w);
        let y2 = (self.origin.y + self.size.h).min(other.origin.y + other.size.h);
        if x1 < x2 && y1 < y2 {
            Some(Rect::new(x1, y1, x2 - x1, y2 - y1))
        } else {
            None
        }
    }

    pub fn is_empty(&self) -> bool {
        self.size.w == 0 || self.size.h == 0
    }
}

/// Subtract `occluder` from `src`, returning up to 4 non-overlapping fragments.
pub fn rect_subtract(src: Rect, occluder: Rect) -> Vec<Rect> {
    let Some(inter) = src.intersect(occluder) else {
        return vec![src];
    };
    let mut result = Vec::with_capacity(4);
    let sx = src.origin.x;
    let sy = src.origin.y;
    let sw = src.size.w;
    let sh = src.size.h;
    let ix = inter.origin.x;
    let iy = inter.origin.y;
    let iw = inter.size.w;
    let ih = inter.size.h;

    // Top strip
    if iy > sy {
        result.push(Rect::new(sx, sy, sw, iy - sy));
    }
    // Bottom strip
    if iy + ih < sy + sh {
        result.push(Rect::new(sx, iy + ih, sw, (sy + sh) - (iy + ih)));
    }
    // Left strip (between top and bottom)
    if ix > sx {
        result.push(Rect::new(sx, iy, ix - sx, ih));
    }
    // Right strip (between top and bottom)
    if ix + iw < sx + sw {
        result.push(Rect::new(ix + iw, iy, (sx + sw) - (ix + iw), ih));
    }
    result
}
