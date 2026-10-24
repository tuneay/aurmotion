//! Glyph contours as our own segments, read through skrifa's pen without hinting.

use skrifa::outline::OutlinePen;

/// One element of a contour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    /// Start a contour.
    Move([f64; 2]),
    /// A line.
    Line([f64; 2]),
    /// A quadratic bezier: control, end.
    Quad([f64; 2], [f64; 2]),
    /// A cubic bezier: two controls, end.
    Cubic([f64; 2], [f64; 2], [f64; 2]),
    /// Close the contour.
    Close,
}

impl Seg {
    /// The segment with every point mapped.
    #[must_use]
    pub fn map(self, m: impl Fn([f64; 2]) -> [f64; 2]) -> Seg {
        match self {
            Seg::Move(p) => Seg::Move(m(p)),
            Seg::Line(p) => Seg::Line(m(p)),
            Seg::Quad(c, p) => Seg::Quad(m(c), m(p)),
            Seg::Cubic(c1, c2, p) => Seg::Cubic(m(c1), m(c2), m(p)),
            Seg::Close => Seg::Close,
        }
    }
}

/// Collects a glyph's contours in font units.
#[derive(Default)]
pub(crate) struct Pen(pub(crate) Vec<Seg>);

fn p(x: f32, y: f32) -> [f64; 2] {
    [f64::from(x), f64::from(y)]
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.push(Seg::Move(p(x, y)));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.push(Seg::Line(p(x, y)));
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.0.push(Seg::Quad(p(cx0, cy0), p(x, y)));
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.0.push(Seg::Cubic(p(cx0, cy0), p(cx1, cy1), p(x, y)));
    }

    fn close(&mut self) {
        self.0.push(Seg::Close);
    }
}
