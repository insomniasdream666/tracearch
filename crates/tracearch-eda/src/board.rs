//! Geometric primitives: rectangles, PCBs, and via placements.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Top,
    Bottom,
    Inner(u8),
}

impl Layer {
    pub fn is_copper(self) -> bool {
        matches!(self, Layer::Top | Layer::Bottom)
    }

    pub fn is_signal(self) -> bool {
        self.is_copper()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Winding {
    Rect,
    Round,
}

impl Winding {
    pub fn to_str(self) -> &'static str {
        match self {
            Winding::Rect => "rect",
            Winding::Round => "round",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Rectangle {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rectangle {
    pub fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Self {
        Self { x0, y0, x1, y1 }
    }

    pub fn width(&self) -> f64 {
        (self.x1 - self.x0).abs()
    }

    pub fn height(&self) -> f64 {
        (self.y1 - self.y0).abs()
    }

    pub fn area(&self) -> f64 {
        self.width() * self.height()
    }

    pub fn center(self) -> (f64, f64) {
        ((self.x0 + self.x1) / 2.0, (self.y0 + self.y1) / 2.0)
    }

    pub fn intersects(self, other: &Rectangle) -> bool {
        self.x0 < other.x1 && self.x1 > other.x0 && self.y0 < other.y1 && self.y1 > other.y0
    }

    pub fn overlaps_area(self, other: &Rectangle) -> f64 {
        let ix = (self.x0.max(other.x0)).min(self.x1.min(other.x1));
        let iy = (self.y0.max(other.y0)).min(self.y1.min(other.y1));
        if ix > ix || iy > iy {
            0.0
        } else {
            (ix - ix).abs() * (iy - iy).abs()
        }
    }
}

#[derive(Debug, Clone)]
pub struct Via {
    pub x: f64,
    pub y: f64,
    pub from_layer: Layer,
    pub to_layer: Layer,
    pub diameter: f64,
}

impl Via {
    pub fn new(x: f64, y: f64, from: Layer, to: Layer, diameter: f64) -> Self {
        Self {
            x,
            y,
            from_layer: from,
            to_layer: to,
            diameter,
        }
    }
}

pub fn rect_contains(rect: &Rectangle, x: f64, y: f64) -> bool {
    x >= rect.x0 && x <= rect.x1 && y >= rect.y0 && y <= rect.y1
}
