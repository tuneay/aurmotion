//! Edge accuracy (`render-mimarisi.md` §12, ADR 0055): a frame against its CPU reference.

use atelier_render::Frame;
use serde::Serialize;

use crate::reference::Reference;

/// How far a frame lies from its reference, per pixel the larger channel: in linear light
/// (`[0, 1]`; between two colors, the coverage error times their contrast) and in the output's
/// sRGB codes (8-bit units: a 16-bit difference over 257).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct EdgeError {
    /// Edge pixels: some vector node covers them partly in the reference.
    pub edge_pixels: u64,
    /// Mean linear error over the edge pixels.
    pub linear_mean: f64,
    /// Largest linear error over every pixel: an edge drawn where the reference has none
    /// counts too.
    pub linear_max: f64,
    /// Largest linear error over the pixels the reference covers fully or not at all.
    pub flat_linear_max: f64,
    /// Where the largest linear error is, `[x, y]`.
    pub at: [u32; 2],
    /// Mean code error over the edge pixels.
    pub mean: f64,
    /// Largest code error over every pixel.
    pub max: f64,
}

/// Measures `frame` against `reference`; both of the same graph.
///
/// # Panics
///
/// The two are of different sizes.
#[must_use]
pub fn edge_error(frame: &Frame, reference: &Reference) -> EdgeError {
    assert_eq!(
        (frame.width, frame.height),
        (reference.width, reference.height),
        "a frame and its reference"
    );
    let (ours, theirs) = (frame.rgb16(), reference.rgb16());
    let codes = ours
        .as_chunks::<3>()
        .0
        .iter()
        .zip(theirs.as_chunks::<3>().0);
    let light = frame
        .linear
        .as_chunks::<4>()
        .0
        .iter()
        .zip(reference.linear.as_chunks::<4>().0);
    let mut e = EdgeError {
        edge_pixels: 0,
        linear_mean: 0.0,
        linear_max: 0.0,
        flat_linear_max: 0.0,
        at: [0, 0],
        mean: 0.0,
        max: 0.0,
    };
    let (mut linear_sum, mut code_sum) = (0.0, 0.0);
    for (i, ((a, b), (p, q))) in codes.zip(light).enumerate() {
        let code = (0..3)
            .map(|c| f64::from(a[c].abs_diff(b[c])) / 257.0)
            .fold(0.0, f64::max);
        let linear = (0..3)
            .map(|c| (f64::from(p[c]) - q[c]).abs())
            .fold(0.0, f64::max);
        if reference.edge[i] {
            e.edge_pixels += 1;
            linear_sum += linear;
            code_sum += code;
        } else {
            e.flat_linear_max = e.flat_linear_max.max(linear);
        }
        e.max = e.max.max(code);
        if linear > e.linear_max {
            let i = u32::try_from(i).unwrap_or(u32::MAX);
            e.linear_max = linear;
            e.at = [i % frame.width, i / frame.width];
        }
    }
    if e.edge_pixels > 0 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "pixel counts are far below 2^53"
        )]
        let n = e.edge_pixels as f64;
        e.linear_mean = linear_sum / n;
        e.mean = code_sum / n;
    }
    e
}
