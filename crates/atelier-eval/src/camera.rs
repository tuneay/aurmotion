//! The film's camera (`spec/02` §1.1, ADR 0096): after every layer has resolved and the
//! adjustment layers have acted, the frame is what the camera sees.
//!
//! - **Framing:** `x` and `y` are the design point at the frame's center, `zoom` how large the
//!   design plane shows. Each is keyframed like a layer's property (`spec/02` §6); without
//!   keyframes it rests: the canvas's center, zoom 1. Without a camera nothing here runs.
//! - **Depth:** a layer `depth_milli` behind the design plane is a plane farther from the
//!   camera, in thousandths of its distance at rest. A pinhole camera at rest frames every plane
//!   as designed; when it moves, a far plane moves less: a pan of `Δ` on the design plane is
//!   `Δ / (1 + d)` on a plane `d` behind it, and a zoom `z` (the camera brought to `1 / z` of
//!   its distance) shows it at `z (1 + d) / (1 + d z)`. Depth 0 is the design plane itself.
//! - **Cut:** a keyframe without `from` that changes its property's value from the one held
//!   before it changes the framing on one frame; one that keeps the value marks a hold. A frame exposed across the cut (ADR 0070's instants) sees the framing after it:
//!   the shutter blurs camera moves, not cuts.
//! - **What moves:** every layer's placement, its blur (a blur is the plane's, as 0006's depth
//!   blur keeps its share of the page under a zoom), its masks, a mark's parting of words, the
//!   clips' masks. A fill is the whole frame at any placement; only its mask moves. A shader
//!   layer takes the view as its placement: the renderer samples it there (ADR 0096).

use atelier_doc::{CameraProperty, Canvas, Document, KeyframeValue, Node};
use atelier_solver::Solution;

use crate::clock::Clock;
use crate::keyframe::{self, Key};
use crate::primitive::real;
use crate::{Clip, Content, EvalError, Layer, Mask};

/// A map from a plane's design pixels to the frame's: `to + scale · (p − from)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct View {
    /// The plane's point that lands on `to`.
    pub(crate) from: [f64; 2],
    /// Where it lands on the frame.
    pub(crate) to: [f64; 2],
    /// How much larger the plane shows.
    pub(crate) scale: f64,
}

impl View {
    /// A point of the plane on the frame.
    pub(crate) fn point(&self, p: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|k| self.to[k] + self.scale * (p[k] - self.from[k]))
    }

    /// A mask in the plane's pixels, on the frame.
    pub(crate) fn mask(&self, mask: Mask) -> Mask {
        match mask {
            Mask::Circle { center, radius } => Mask::Circle {
                center: self.point(center),
                radius: radius * self.scale,
            },
            Mask::Edges {
                toward,
                open,
                glyphs,
            } => Mask::Edges {
                toward: self.to[0] + self.scale * (toward - self.from[0]),
                open,
                glyphs,
            },
        }
    }

    /// A layer's placement, blur, mask and parting of words, on the frame.
    pub(crate) fn place(&self, layer: &mut Layer) {
        layer.transform.translate = self.point(layer.transform.translate);
        layer.transform.scale *= self.scale;
        layer.blur *= self.scale;
        if let Some(mask) = layer.mask {
            layer.mask = Some(self.mask(mask));
        }
        if let Content::Text {
            parting: Some(parting),
            ..
        } = &mut layer.content
        {
            parting.center = self.to[0] + self.scale * (parting.center - self.from[0]);
            parting.width *= self.scale;
        }
    }
}

/// The camera's framing at an instant.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Framing {
    /// The design point at the frame's center.
    look: [f64; 2],
    /// How large the design plane shows.
    zoom: f64,
}

/// Applies the film's camera to the resolved layers and the clips. Without a camera, or with it
/// at rest, nothing changes.
///
/// # Errors
///
/// A camera keyframe the solution does not hold, or a curve that is not a motion token.
pub(crate) fn apply(
    doc: &Document,
    canvas: Canvas,
    clock: &Clock<'_>,
    layers: &mut [Layer],
    clips: &mut [Clip],
) -> Result<(), EvalError> {
    let Some(framing) = framing(doc, canvas, clock)? else {
        return Ok(());
    };
    let center = [real(canvas.width_px) / 2.0, real(canvas.height_px) / 2.0];
    let depth = |id: &str| match doc.nodes.get(id) {
        Some(Node::Layer(layer)) => layer.depth_milli.unwrap_or(0),
        _ => 0,
    };
    for layer in layers.iter_mut() {
        let Some(view) = view(framing, center, depth(layer.id.as_str())) else {
            continue;
        };
        if matches!(layer.content, Content::Fill { .. }) {
            layer.mask = layer.mask.map(|m| view.mask(m));
        } else {
            view.place(layer);
        }
    }
    for clip in clips.iter_mut() {
        if let Some(view) = view(framing, center, depth(clip.by.as_str())) {
            clip.mask = view.mask(clip.mask);
        }
    }
    Ok(())
}

/// The view of a plane `depth_milli` behind the design plane; `None` at rest.
fn view(framing: Framing, center: [f64; 2], depth_milli: i64) -> Option<View> {
    #[expect(clippy::float_cmp, reason = "rest is the exact identity")]
    let rest = framing.look == center && framing.zoom == 1.0;
    if rest {
        return None;
    }
    if depth_milli == 0 {
        return Some(View {
            from: framing.look,
            to: center,
            scale: framing.zoom,
        });
    }
    let d = real(depth_milli) / 1000.0;
    let k = 1.0 + d;
    Some(View {
        from: [0, 1].map(|i| center[i] + (framing.look[i] - center[i]) / k),
        to: center,
        scale: framing.zoom * k / (1.0 + d * framing.zoom),
    })
}

/// The camera at the clock's instant; `None` without one.
fn framing(
    doc: &Document,
    canvas: Canvas,
    clock: &Clock<'_>,
) -> Result<Option<Framing>, EvalError> {
    let Some(Node::Film(film)) = doc.nodes.get("film") else {
        return Ok(None);
    };
    let Some(camera) = &film.camera else {
        return Ok(None);
    };
    let solution = clock.solution;
    let mut properties: [Vec<Key<'_>>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut cuts = Vec::new();
    for (k, key) in &camera.keyframes {
        let path = format!("nodes/film/camera/keyframes/{k}");
        let unsolved = || EvalError::inconsistent(&path, "the keyframe is not solved");
        let ticks = solution.camera_keyframe(k.as_str()).ok_or_else(unsolved)?;
        let frame = solution
            .camera_keyframe_frame(k.as_str(), clock.film_fps())
            .ok_or_else(unsolved)?;
        let value = keyframe::number(&key.value)
            .ok_or_else(|| EvalError::inconsistent(&path, "not a px or milli value"))?;
        properties[slot(key.property)].push(Key {
            ticks,
            frame: frame * clock.scale(),
            value: match key.property {
                CameraProperty::Zoom => value / 1000.0,
                CameraProperty::X | CameraProperty::Y => value,
            },
            id: k,
            from: key.from.as_ref().map(|f| (f, key.curve.as_ref())),
            path,
        });
    }
    for keys in &mut properties {
        // At one instant the arrival before the cut (`spec/02` §1.1).
        keys.sort_by(|a, b| {
            (a.ticks, a.from.is_none(), a.id).cmp(&(b.ticks, b.from.is_none(), b.id))
        });
        #[expect(clippy::float_cmp, reason = "a held value is the keyframe's own")]
        cuts.extend(
            keys.windows(2)
                .filter(|w| w[1].from.is_none() && w[1].value != w[0].value)
                .map(|w| w[1].frame),
        );
    }
    // A frame exposed across a cut sees the framing after it.
    let now = cuts
        .iter()
        .copied()
        .filter(|&c| c <= clock.film_frame() * clock.scale())
        .max()
        .map_or(clock.now(), |cut| clock.now().max(cut));
    let center = [real(canvas.width_px) / 2.0, real(canvas.height_px) / 2.0];
    let [x, y, zoom] = &properties;
    Ok(Some(Framing {
        look: [
            keyframe::at(doc, clock, x, now)?.unwrap_or(center[0]),
            keyframe::at(doc, clock, y, now)?.unwrap_or(center[1]),
        ],
        zoom: keyframe::at(doc, clock, zoom, now)?.unwrap_or(1.0),
    }))
}

/// A property's place among the three.
fn slot(property: CameraProperty) -> usize {
    match property {
        CameraProperty::X => 0,
        CameraProperty::Y => 1,
        CameraProperty::Zoom => 2,
    }
}

/// The frames, at the film's rate, on which the camera cuts: each keyframe without `from` that
/// changes the value its property held, in order, each once (`spec/02` §1.1). Telemetry reads
/// no motion across them.
#[must_use]
pub fn cuts(doc: &Document, solution: &Solution) -> Vec<i64> {
    let Some(Node::Film(film)) = doc.nodes.get("film") else {
        return Vec::new();
    };
    let Some(camera) = &film.camera else {
        return Vec::new();
    };
    let mut by_property: [Vec<(i128, bool, &str, &KeyframeValue)>; 3] =
        [Vec::new(), Vec::new(), Vec::new()];
    for (k, key) in &camera.keyframes {
        if let Some(ticks) = solution.camera_keyframe(k.as_str()) {
            by_property[slot(key.property)].push((
                ticks,
                key.from.is_none(),
                k.as_str(),
                &key.value,
            ));
        }
    }
    let mut cuts = Vec::new();
    for keys in &mut by_property {
        keys.sort_unstable_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2)));
        for w in keys.windows(2) {
            let ((_, _, _, held), (ticks, cut, _, value)) = (w[0], w[1]);
            if cut
                && value != held
                && let Some(frame) = solution_frame(solution, film.fps, ticks)
            {
                cuts.push(frame);
            }
        }
    }
    cuts.sort_unstable();
    cuts.dedup();
    cuts
}

/// The frame an exact instant falls on at `fps` (`spec/01` §6.4).
fn solution_frame(solution: &Solution, fps: atelier_doc::Fps, ticks: i128) -> Option<i64> {
    atelier_solver::frame(ticks, solution.ticks_per_ms(), fps)
}
