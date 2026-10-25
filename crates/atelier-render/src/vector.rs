//! Vector geometry and the 2D rasterizer abstraction (ADR 0004, ADR 0031).
//!
//! The rasterizer draws **coverage only**: the union of a node's fills, white on transparent,
//! its alpha the analytic edge coverage. Color, opacity and blending happen in the compositor
//! in linear f32 (`render-mimarisi.md` §0, rules 1 and 2). The trait names no Vello type, so a
//! Skia (Graphite) backend can stand behind it if Vello fails its gate (A2.5).

use std::fmt;

use crate::gpu::Gpu;

/// One element of a path, in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathEl {
    /// Start a subpath.
    MoveTo([f64; 2]),
    /// A line.
    LineTo([f64; 2]),
    /// A quadratic bezier: control, end.
    QuadTo([f64; 2], [f64; 2]),
    /// A cubic bezier: two controls, end.
    CubicTo([f64; 2], [f64; 2], [f64; 2]),
    /// Close the subpath.
    Close,
}

impl PathEl {
    /// The element with every point mapped.
    #[must_use]
    pub fn map(self, m: impl Fn([f64; 2]) -> [f64; 2]) -> PathEl {
        match self {
            PathEl::MoveTo(p) => PathEl::MoveTo(m(p)),
            PathEl::LineTo(p) => PathEl::LineTo(m(p)),
            PathEl::QuadTo(c, p) => PathEl::QuadTo(m(c), m(p)),
            PathEl::CubicTo(c1, c2, p) => PathEl::CubicTo(m(c1), m(c2), m(p)),
            PathEl::Close => PathEl::Close,
        }
    }
}

/// How a fill decides inside from outside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FillRule {
    /// Nonzero winding.
    NonZero,
    /// Even-odd.
    EvenOdd,
}

/// One filled path.
#[derive(Clone, Debug, PartialEq)]
pub struct Fill {
    /// The path, in canvas pixels.
    pub path: Vec<PathEl>,
    /// The fill rule.
    pub rule: FillRule,
}

/// A coverage target: `Rgba8Unorm`, `width × height`, its alpha the union coverage of the
/// fills, its color premultiplied white. The compositor reads only the alpha.
#[derive(Debug)]
pub struct Coverage {
    /// The texture.
    pub texture: wgpu::Texture,
}

/// A 2D rasterizer behind which Vello stands, with a door open for Skia (Graphite).
pub trait VectorBackend {
    /// The backend, its exact version and how it is set, for the render record.
    fn name(&self) -> String;

    /// Rasterizes the union coverage of `fills` into a fresh `width × height` target.
    ///
    /// # Errors
    ///
    /// The backend failed on this device.
    fn coverage(
        &mut self,
        gpu: &Gpu,
        fills: &[Fill],
        width: u32,
        height: u32,
    ) -> Result<Coverage, BackendError>;

    /// The most rows, a multiple of 16, one coverage `width` px wide may have: a taller target
    /// is drawn in bands (ADR 0069).
    fn max_rows(&self, width: u32) -> u32;
}

/// A rasterizer's failure, with its own message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendError(pub String);

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A vector asset as fills in its own units, with the bounds of the geometry.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    /// The fills, in the asset's user units; colors are not kept.
    pub fills: Vec<Fill>,
    /// `[left, top, right, bottom]` of the geometry.
    pub bounds: [f64; 4],
}

impl Shape {
    /// Reads an SVG as a silhouette (ADR 0031): filled paths with their transforms. Anything
    /// the silhouette cannot honor is refused by name, never dropped: strokes, masks, clip
    /// paths, filters, group opacity, images, text, hidden or unfilled paths.
    ///
    /// # Errors
    ///
    /// The SVG does not parse, uses one of those, or has no geometry.
    pub fn from_svg(bytes: &[u8]) -> Result<Shape, String> {
        let tree = usvg::Tree::from_data(bytes, &usvg::Options::default())
            .map_err(|e| format!("the SVG does not parse: {e}"))?;
        let mut fills = Vec::new();
        collect(tree.root(), &mut fills)?;
        if fills.is_empty() {
            return Err("the SVG has no filled path".into());
        }
        let b = tree.root().abs_bounding_box();
        let bounds = [b.left(), b.top(), b.right(), b.bottom()].map(f64::from);
        if bounds[2] <= bounds[0] && bounds[3] <= bounds[1] {
            return Err("the SVG's geometry has no extent".into());
        }
        Ok(Shape { fills, bounds })
    }

    /// The larger side of the bounds.
    #[must_use]
    pub fn extent(&self) -> f64 {
        (self.bounds[2] - self.bounds[0]).max(self.bounds[3] - self.bounds[1])
    }

    /// The bounds' center.
    #[must_use]
    pub fn center(&self) -> [f64; 2] {
        [
            f64::midpoint(self.bounds[0], self.bounds[2]),
            f64::midpoint(self.bounds[1], self.bounds[3]),
        ]
    }

    /// The fills mapped by `p ↦ scale·p + offset`.
    #[must_use]
    pub fn mapped(&self, scale: f64, offset: [f64; 2]) -> Vec<Fill> {
        self.mapped_by(|p| [scale * p[0] + offset[0], scale * p[1] + offset[1]])
    }

    /// The fills with every point mapped by `m`.
    #[must_use]
    pub fn mapped_by(&self, m: impl Fn([f64; 2]) -> [f64; 2]) -> Vec<Fill> {
        self.fills
            .iter()
            .map(|f| Fill {
                rule: f.rule,
                path: f
                    .path
                    .iter()
                    .map(|el| match *el {
                        PathEl::MoveTo(p) => PathEl::MoveTo(m(p)),
                        PathEl::LineTo(p) => PathEl::LineTo(m(p)),
                        PathEl::QuadTo(c, p) => PathEl::QuadTo(m(c), m(p)),
                        PathEl::CubicTo(c1, c2, p) => PathEl::CubicTo(m(c1), m(c2), m(p)),
                        PathEl::Close => PathEl::Close,
                    })
                    .collect(),
            })
            .collect()
    }
}

fn collect(group: &usvg::Group, out: &mut Vec<Fill>) -> Result<(), String> {
    let id = |id: &str| {
        if id.is_empty() {
            String::new()
        } else {
            format!(" '{id}'")
        }
    };
    if group.clip_path().is_some() {
        return Err(format!("group{} has a clip path", id(group.id())));
    }
    if group.mask().is_some() {
        return Err(format!("group{} has a mask", id(group.id())));
    }
    if !group.filters().is_empty() {
        return Err(format!("group{} has a filter", id(group.id())));
    }
    if group.opacity().get() < 1.0 {
        return Err(format!("group{} has an opacity", id(group.id())));
    }
    for node in group.children() {
        match node {
            usvg::Node::Group(g) => collect(g, out)?,
            usvg::Node::Path(p) => {
                out.push(fill(p).map_err(|e| format!("path{} {e}", id(p.id())))?);
            }
            usvg::Node::Image(i) => return Err(format!("image{} is not vector", id(i.id()))),
            usvg::Node::Text(t) => return Err(format!("text{} is not outlined", id(t.id()))),
        }
    }
    Ok(())
}

fn fill(path: &usvg::Path) -> Result<Fill, &'static str> {
    use usvg::tiny_skia_path::PathSegment as S;
    if path.stroke().is_some() {
        return Err("has a stroke; outline it");
    }
    let Some(paint) = path.fill() else {
        return Err("has no fill");
    };
    if paint.opacity().get() < 1.0 {
        return Err("has a fill opacity");
    }
    if !path.is_visible() {
        return Err("is hidden");
    }
    let t = path.abs_transform();
    let [sx, kx, ky, sy, tx, ty] = [t.sx, t.kx, t.ky, t.sy, t.tx, t.ty].map(f64::from);
    let m = |p: usvg::tiny_skia_path::Point| {
        let (x, y) = (f64::from(p.x), f64::from(p.y));
        [sx * x + kx * y + tx, ky * x + sy * y + ty]
    };
    let elements = path
        .data()
        .segments()
        .map(|s| match s {
            S::MoveTo(p) => PathEl::MoveTo(m(p)),
            S::LineTo(p) => PathEl::LineTo(m(p)),
            S::QuadTo(c, p) => PathEl::QuadTo(m(c), m(p)),
            S::CubicTo(c1, c2, p) => PathEl::CubicTo(m(c1), m(c2), m(p)),
            S::Close => PathEl::Close,
        })
        .collect();
    Ok(Fill {
        path: elements,
        rule: match paint.rule() {
            usvg::FillRule::NonZero => FillRule::NonZero,
            usvg::FillRule::EvenOdd => FillRule::EvenOdd,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50">
        <g transform="translate(10 5)"><path d="M0 0H20V40H0Z" fill="#123456"/></g></svg>"##;

    #[test]
    fn an_svg_reads_as_transformed_fills_with_tight_bounds() {
        let shape = Shape::from_svg(SQUARE.as_bytes()).expect("a plain path");
        assert_eq!(shape.bounds, [10.0, 5.0, 30.0, 45.0]);
        assert_eq!(shape.extent(), 40.0);
        assert_eq!(shape.center(), [20.0, 25.0]);
        assert_eq!(shape.fills.len(), 1);
        assert_eq!(shape.fills[0].rule, FillRule::NonZero);
        assert_eq!(shape.fills[0].path[0], PathEl::MoveTo([10.0, 5.0]));
    }

    #[test]
    fn what_a_silhouette_cannot_honor_is_refused_by_name() {
        let cases = [
            (r#"<path d="M0 0H9V9Z" fill="red" stroke="red"/>"#, "stroke"),
            (r#"<path d="M0 0H9V9Z" fill="none"/>"#, "no fill"),
            (
                r#"<path d="M0 0H9V9Z" fill="red" fill-opacity="0.5"/>"#,
                "fill opacity",
            ),
            (r#"<g opacity="0.5"><path d="M0 0H9V9Z"/></g>"#, "opacity"),
            (
                r##"<mask id="m"><rect width="9" height="9" fill="#fff"/></mask><g mask="url(#m)"><path d="M0 0H9V9Z"/></g>"##,
                "mask",
            ),
            ("", "no filled path"),
        ];
        for (body, want) in cases {
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">{body}</svg>"#
            );
            let err = Shape::from_svg(svg.as_bytes()).expect_err(want);
            assert!(err.contains(want), "{body}: {err}");
        }
    }

    #[test]
    fn mapping_scales_then_translates() {
        let shape = Shape::from_svg(SQUARE.as_bytes()).expect("a plain path");
        let fills = shape.mapped(2.0, [1.0, -1.0]);
        assert_eq!(fills[0].path[0], PathEl::MoveTo([21.0, 9.0]));
    }
}
