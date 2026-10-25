//! How a frame is exposed (ADR 0069, ADR 0070): which layers move across it, and, with the
//! shutter open, the instants a moving layer's coverage is the mean of.
//!
//! - **Moving:** a layer whose place or drawing differs half a frame before or after the frame
//!   (opacity alone is not motion). Its vector node is supersampled (`render-mimarisi.md` §4:
//!   sub-pixel motion), as text always is.
//! - **Shutter:** the document's (`film.shutter`, ADR 0087); without one it is closed, and the
//!   engine has no angle of its own (ADR 0095).
//! - **Instants:** the shutter is open `angle` of the frame's 360°, centered on it
//!   (`render-mimarisi.md` §7). A moving layer's edges travel `D` px between the shutter's
//!   opening and closing (its geometry's bounds, analytically, from the evaluator); it is
//!   sampled at `n = ⌈D / STEP_PX⌉` instants, at most [`MAX_INSTANTS`], the centers of `n`
//!   equal slices of the open time. Each instant weighs `1 / n` times the layer's opacity there
//!   over its opacity at the frame. A still layer, or one moving less than a pixel, is the
//!   frame's own instant: its bits are what they are with the shutter closed.
//!
//! Layers are the frame's: one that starts or ends at the frame is not drawn into its neighbor
//! by the shutter (`render-mimarisi.md` §7 blurs motion, not cuts).

use atelier_doc::{Document, Node};
use atelier_eval::{Offset, Scene, evaluate, evaluate_at};
use atelier_render::{
    Assets, Exposure, Fill, Moment, Op, PathEl, RenderGraph, compile, compile_exposed,
};
use atelier_solver::Solution;

use crate::EngineError;

/// A shutter: open `angle_mdeg` thousandths of a degree of the frame's 360°, centered on the
/// frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shutter {
    /// Thousandths of a degree, 0 to 360 000.
    pub angle_mdeg: u32,
}

impl Shutter {
    /// Closed: no motion blur. A film without `film.shutter` renders so (ADR 0087 §2).
    pub const CLOSED: Shutter = Shutter { angle_mdeg: 0 };

    /// `render-mimarisi.md` §7's open shutter, 180° (öneri): for measuring a film that does not
    /// carry one (ADR 0070).
    pub const HALF: Shutter = Shutter {
        angle_mdeg: 180_000,
    };

    /// The document's shutter: `film.shutter`'s angle, or closed without one.
    #[must_use]
    pub fn of(doc: &Document) -> Shutter {
        let angle = match doc.nodes.get("film") {
            Some(Node::Film(film)) => film.shutter.map_or(0, |s| s.angle_mdeg),
            _ => 0,
        };
        Shutter {
            angle_mdeg: u32::try_from(angle.clamp(0, 360_000)).unwrap_or(0),
        }
    }
}

/// The most instants a layer takes under the shutter: the `final` profile's
/// (`render-mimarisi.md` §9).
pub const MAX_INSTANTS: u32 = 32;

/// The widest step a moving edge takes between two instants, px: area coverage of a straight
/// edge at instants a pixel apart sums to the open shutter's own linear ramp, with no plateau
/// between (ADR 0070).
pub const STEP_PX: f64 = 1.0;

/// Frame `n`'s render graph: its layers, the moving ones supersampled, and with the document's
/// shutter open each moving layer's instants.
///
/// # Errors
///
/// The frame, or an instant of it, does not evaluate or compile.
pub fn frame_graph(
    doc: &Document,
    solution: &Solution,
    n: i64,
    assets: &Assets,
) -> Result<RenderGraph, EngineError> {
    frame_graph_with(doc, solution, n, assets, Shutter::of(doc))
}

/// [`frame_graph`] with `shutter` in place of the document's: for measuring motion blur on a
/// film that carries no shutter (ADR 0070).
///
/// # Errors
///
/// As [`frame_graph`].
pub fn frame_graph_with(
    doc: &Document,
    solution: &Solution,
    n: i64,
    assets: &Assets,
    shutter: Shutter,
) -> Result<RenderGraph, EngineError> {
    let at = |offset: Offset| evaluate_at(doc, solution, n, offset).map_err(EngineError::Eval);
    let center = evaluate(doc, solution, n).map_err(EngineError::Eval)?;
    let neighbors = [
        at(Offset { num: -1, den: 2 })?,
        at(Offset { num: 1, den: 2 })?,
    ];
    let mut exposure = Exposure {
        shutter_mdeg: shutter.angle_mdeg.min(360_000),
        ..Exposure::default()
    };
    for (i, layer) in center.layers.iter().enumerate() {
        #[expect(clippy::float_cmp, reason = "any change of blur at all is a move")]
        let moved = neighbors.iter().any(|s| {
            let other = &s.layers[i];
            other.transform != layer.transform
                || other.content != layer.content
                || other.mask != layer.mask
                || other.blur != layer.blur
        });
        if moved {
            exposure.moving.insert(layer.id.as_str().to_owned());
        }
    }
    // A clip whose mask moves has its mask supersampled (ADR 0084).
    for clip in &center.clips {
        let moved = neighbors.iter().any(|s| {
            s.clips
                .iter()
                .find(|c| c.by == clip.by)
                .is_none_or(|c| c.mask != clip.mask)
        });
        if moved {
            exposure.moving.insert(clip.by.as_str().to_owned());
        }
    }
    if exposure.shutter_mdeg > 0 {
        let (angle, half) = turn(exposure.shutter_mdeg);
        for (i, layer) in center.layers.iter().enumerate() {
            if !exposure.moving.contains(layer.id.as_str()) || layer.opacity == 0.0 {
                continue;
            }
            let bounds = |s: &Scene| -> Result<Option<[f64; 4]>, EngineError> {
                Ok(drawn(s, i, assets)?.map(|(fills, _)| bounds(&fills)))
            };
            let open = bounds(&at(Offset {
                num: -angle,
                den: half,
            })?)?;
            let close = bounds(&at(Offset {
                num: angle,
                den: half,
            })?)?;
            let (Some(open), Some(close)) = (open, close) else {
                continue;
            };
            let travel = (0..4)
                .map(|k| (open[k] - close[k]).abs())
                .fold(0.0, f64::max);
            let count = instants(travel);
            if count < 2 {
                continue;
            }
            let mut moments = Vec::new();
            for k in 0..count {
                let num = angle * (2 * i64::from(k) + 1 - i64::from(count));
                let scene = at(Offset {
                    num,
                    den: half * i64::from(count),
                })?;
                let Some((fills, drawn)) = drawn(&scene, i, assets)? else {
                    continue;
                };
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "f32 is the working precision"
                )]
                let weight = (scene.layers[i].opacity / (f64::from(count) * layer.opacity)) as f32;
                moments.push(Moment {
                    weight,
                    fills,
                    drawn,
                });
            }
            exposure
                .moments
                .insert(layer.id.as_str().to_owned(), moments);
        }
    }
    compile_exposed(&center, assets, &exposure).map_err(EngineError::Render)
}

/// The angle and two full turns (720°) in the angle's coarsest unit of a thousandth, a
/// hundredth, a tenth or a whole degree: the shutter is open `angle / turns` of a frame each
/// side of it. A scene between frames is read on the grid its offset's denominator makes
/// (`Clock`), and T70's glide starts on that grid, so the unit is part of the frame: a
/// whole-degree angle keeps ADR 0070's `angle / 720` instants, bit for bit (ADR 0095).
fn turn(angle_mdeg: u32) -> (i64, i64) {
    let mut unit = 1000;
    while unit > 1 && !angle_mdeg.is_multiple_of(unit) {
        unit /= 10;
    }
    let unit = i64::from(unit);
    (i64::from(angle_mdeg) / unit, 720_000 / unit)
}

/// Instants for an edge that travels `travel` px under the shutter: one per [`STEP_PX`], at
/// least one, at most [`MAX_INSTANTS`].
#[must_use]
pub fn instants(travel: f64) -> u32 {
    let steps = (travel / STEP_PX).ceil();
    if steps >= f64::from(MAX_INSTANTS) {
        MAX_INSTANTS
    } else if steps >= 1.0 {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a whole number in [1, MAX_INSTANTS)"
        )]
        let n = steps as u32;
        n
    } else {
        1
    }
}

/// A vector node's fills and drawn geometry.
type Geometry = (Vec<Fill>, Vec<Fill>);

/// Layer `i` of `scene` alone through the graph: its vector node's fills and drawn geometry, if
/// it draws exactly one (a layer drawn in several runs or with a mask takes no instants: its
/// moving parts are not one coverage).
fn drawn(scene: &Scene, i: usize, assets: &Assets) -> Result<Option<Geometry>, EngineError> {
    let layer = &scene.layers[i];
    if layer.mask.is_some() {
        return Ok(None);
    }
    let alone = Scene {
        layers: vec![layer.clone()],
        clips: Vec::new(),
        ..scene.clone()
    };
    let graph = compile(&alone, assets).map_err(EngineError::Render)?;
    let mut vectors = graph.nodes.into_iter().filter_map(|node| match node.op {
        Op::Vector { fills, drawn, .. } => Some((fills, drawn)),
        Op::Composite { .. } | Op::Shader { .. } => None,
    });
    let first = vectors.next();
    Ok(if vectors.next().is_some() {
        None
    } else {
        first
    })
}

/// The fills' bounds, `[x0, y0, x1, y1]`, over every point of their paths.
fn bounds(fills: &[Fill]) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    let mut add = |p: [f64; 2]| {
        b = [
            b[0].min(p[0]),
            b[1].min(p[1]),
            b[2].max(p[0]),
            b[3].max(p[1]),
        ];
    };
    for fill in fills {
        for el in &fill.path {
            match *el {
                PathEl::MoveTo(p) | PathEl::LineTo(p) => add(p),
                PathEl::QuadTo(c, p) => {
                    add(c);
                    add(p);
                }
                PathEl::CubicTo(c1, c2, p) => {
                    add(c1);
                    add(c2);
                    add(p);
                }
                PathEl::Close => {}
            }
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_turn_is_in_the_angles_coarsest_unit() {
        assert_eq!(turn(180_000), (180, 720));
        assert_eq!(turn(172_800), (1728, 7200));
        assert_eq!(turn(90_250), (9025, 72_000));
        assert_eq!(turn(1), (1, 720_000));
        assert_eq!(turn(360_000), (360, 720));
    }

    #[test]
    fn instants_follow_the_travel() {
        assert_eq!(instants(0.0), 1);
        assert_eq!(instants(0.6), 1);
        assert_eq!(instants(1.0), 1);
        assert_eq!(instants(1.2), 2);
        assert_eq!(instants(12.0), 12);
        assert_eq!(instants(31.5), 32);
        assert_eq!(instants(400.0), MAX_INSTANTS);
    }
}
