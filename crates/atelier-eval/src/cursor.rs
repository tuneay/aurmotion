//! `cursor@1` (T06, ADR 0086): a pointer that acts like a hand, measured on 0001 and 0002
//! (`references/product-explainer/0001-elevenlabs-agents-architect/motion-measurements.json`).
//! Its tip rests on (`x`, `y`). `move` brings it there from (`from_x`, `from_y`) along the
//! motion's curve, in a straight line (0001: 0.41 px off a 188 px chord); `press` jabs it toward
//! where it points and back, the cursor neither scaling nor turning (0001: the button presses,
//! the cursor jabs); `enter` and `exit` fade it. Named (`label` = `name`), a tag with the
//! collaborator's name rides beside it and `turn` swings the arrow round the tag (0002). The
//! arrow is our own drawing of the pointer convention, not an operating system's asset.

use atelier_doc::{Id, Layer, PropValue, Role};

use crate::channel::Writer;
use crate::clock::Clock;
use crate::motion::Timed;
use crate::primitive::{Cx, Props, color, fade, placed, real, type_spec};
use crate::{
    Align, Backing, Content, EvalError, FillRule, Paint, Part, Path, Seg, Transform, keyframe,
};

/// The arrow, its tip on the origin, one unit tall, y down: a straight left edge, a notched
/// base and no tail, 0.85 wide (0001's fill box is 46 × 54 px).
const ARROW: [[f64; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [0.3, 0.7], [0.85, 0.66]];

/// The rim's width in arrow heights: 0001's white outline is ~3 px on a 54 px arrow.
const RIM: f64 = 3.0 / 54.0;

/// The press's jab in arrow heights: 0.27 (send, 14.6 px on 54 px) and 0.36 (Approve, 48 px on
/// 133 px), their mean.
const JAB: f64 = f64::midpoint(14.58 / 54.0, 48.01 / 133.0);

/// The jab's shape over the press (0001's send click, frames 615–626): out by 3/11, held to
/// 4/11, back by the end.
const JAB_OUT: f64 = 3.0 / 11.0;
/// Where the jab starts back.
const JAB_HOLD: f64 = 4.0 / 11.0;

/// The tag's height in arrow heights: the arrow is 0.39–0.45 of its pill (0002: 22.6/50,
/// 17.6/40, 12.9/33), median 0.44.
const TAG_HEIGHT: f64 = 1.0 / 0.44;
/// The room each side of the name, in tag heights (0002: 0.42).
const TAG_PAD: f64 = 0.42;
/// The tag's center from the tip, in tag heights: 0002's front cursor (Jake), (58.7, 42.4) px
/// from a 50 px pill.
const TAG_FROM_TIP: [f64; 2] = [58.7 / 50.0, 42.4 / 50.0];

/// The cursor's drawing at rest and its place. A pointer's origin is its tip; a named
/// cursor's is its tag's center, so that `turn` swings the arrow round the tag.
pub(crate) fn rest(
    cx: &Cx<'_>,
    clock: &Clock<'_>,
    id: &Id,
    layer: &Layer,
) -> Result<(Content, Transform), EvalError> {
    let doc = cx.doc;
    let props = Props { doc, id, layer };
    let size = real(props.px("size")?);
    let animated = |name: &str| -> Result<f64, EvalError> {
        let fixed = real(props.px(name)?);
        Ok(keyframe::value(doc, clock, id, layer, name)?
            .or_else(|| placed(clock, id, name))
            .unwrap_or(fixed))
    };
    let tip = [animated("x")?, animated("y")?];
    let named = matches!(props.get("label")?, PropValue::Enum(l) if l.as_str() == "name");
    let height = TAG_HEIGHT * size;
    // The tip in the layer's own coordinates.
    let local_tip = if named {
        [-TAG_FROM_TIP[0] * height, -TAG_FROM_TIP[1] * height]
    } else {
        [0.0, 0.0]
    };
    let arrow: Vec<[f64; 2]> = ARROW
        .iter()
        .map(|p| [local_tip[0] + p[0] * size, local_tip[1] + p[1] * size])
        .collect();
    let mut parts = vec![
        Part::Paths {
            paths: vec![polygon(&grown(&arrow, RIM * size))],
            paint: Paint::solid(props.color("rim")?),
        },
        Part::Paths {
            paths: vec![polygon(&arrow)],
            paint: Paint::solid(props.color("color")?),
        },
    ];
    if named {
        let path = format!("nodes/{id}/props");
        let name = match layer.props.get("name") {
            Some(PropValue::Text(t)) => t.as_str().to_owned(),
            _ => return Err(EvalError::inconsistent(&path, "a named cursor has a name")),
        };
        let token = |key: &str| match layer.props.get(key) {
            Some(PropValue::Token(t)) => Ok(t),
            _ => Err(EvalError::inconsistent(
                format!("{path}/{key}"),
                "not a token",
            )),
        };
        parts.push(Part::Text {
            text: name,
            language: cx.language.clone(),
            style: type_spec(doc, token("style")?, &format!("{path}/style"))?,
            align: Align::Center,
            at: [0.0, 0.0],
            paint: Paint::solid(color(doc, token("tag_ink")?, &format!("{path}/tag_ink"))?),
            backing: Some(Backing {
                height,
                pad: TAG_PAD * height,
                paint: Paint::solid(color(doc, token("tag")?, &format!("{path}/tag"))?),
            }),
        });
    }
    let origin = [tip[0] - local_tip[0], tip[1] - local_tip[1]];
    Ok((
        Content::Drawing(parts),
        Transform {
            translate: origin,
            scale: 1.0,
            rotate: 0.0,
        },
    ))
}

/// A cursor's motion: `enter` and `exit` fade it, `move` carries its tip in from (`from_x`,
/// `from_y`) on the canvas to its rest at `rest`, `press` jabs it up and left by `JAB` arrow
/// heights and back, `turn` swings it `by` degrees round its origin.
pub(crate) fn motion(
    m: &Timed<'_>,
    p: f64,
    motion: &atelier_doc::Motion,
    (rest, size): ([f64; 2], f64),
    w: &mut Writer<'_>,
) -> Result<(), EvalError> {
    let prop = |name: &str| match motion.props.get(name) {
        Some(PropValue::Px(n) | PropValue::Mdeg(n)) => Ok(real(*n)),
        _ => Err(EvalError::inconsistent(w.path, format!("no {name}"))),
    };
    match (m.slot.as_str(), m.role) {
        ("enter" | "exit", _) => fade(m, p, w),
        ("move", Role::Standard) => {
            let from = [prop("from_x")?, prop("from_y")?];
            // The way left to the rest, shrinking to nothing along the curve.
            w.translate(
                "tip",
                [
                    (from[0] - rest[0]) * (1.0 - p),
                    (from[1] - rest[1]) * (1.0 - p),
                ],
            )
        }
        ("press", Role::Standard) => {
            let d = JAB * size * jab(p) / std::f64::consts::SQRT_2;
            w.translate("jab", [-d, -d])
        }
        ("turn", Role::Standard) => w.rotate("heading", prop("by")? / 1000.0 * p),
        _ => Err(EvalError::inconsistent(w.path, "not a cursor motion")),
    }
}

/// The jab's share of its reach at the press's progress `p`: out on a smoothstep by
/// `JAB_OUT`, held to `JAB_HOLD`, back on a smoothstep by the end.
fn jab(p: f64) -> f64 {
    let smooth = |u: f64| {
        let u = u.clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    if p <= 0.0 || p >= 1.0 {
        0.0
    } else if p < JAB_OUT {
        smooth(p / JAB_OUT)
    } else if p < JAB_HOLD {
        1.0
    } else {
        1.0 - smooth((p - JAB_HOLD) / (1.0 - JAB_HOLD))
    }
}

/// A closed polygon as a path.
fn polygon(points: &[[f64; 2]]) -> Path {
    let mut segs = Vec::with_capacity(points.len() + 1);
    for (i, p) in points.iter().enumerate() {
        segs.push(if i == 0 { Seg::Move(*p) } else { Seg::Line(*p) });
    }
    segs.push(Seg::Close);
    Path {
        segs,
        rule: FillRule::NonZero,
    }
}

/// A polygon grown outward by `d`: each edge moved out along its normal, each corner where two
/// moved edges meet. The arrow's corners are mild enough that every miter is short.
fn grown(points: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let n = points.len();
    // Its winding decides which side of an edge is outside.
    let area: f64 = (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let side = if area > 0.0 { 1.0 } else { -1.0 };
    let normal = |a: [f64; 2], b: [f64; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = (dx * dx + dy * dy).sqrt();
        [side * dy / len, -side * dx / len]
    };
    (0..n)
        .map(|i| {
            let (prev, here, next) = (points[(i + n - 1) % n], points[i], points[(i + 1) % n]);
            let (n1, n2) = (normal(prev, here), normal(here, next));
            let bisector = [n1[0] + n2[0], n1[1] + n2[1]];
            let dot = 1.0 + n1[0] * n2[0] + n1[1] * n2[1];
            [
                here[0] + d * bisector[0] / dot,
                here[1] + d * bisector[1] / dot,
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_jab_goes_out_holds_and_comes_back() {
        assert_eq!(jab(0.0), 0.0);
        assert_eq!(jab(JAB_OUT), 1.0);
        assert_eq!(jab(0.3), 1.0);
        assert!(jab(0.7) > 0.0 && jab(0.7) < 1.0);
        assert_eq!(jab(1.0), 0.0);
        // 0001: 14.6 px on a 54 px arrow, 48 px on a 133 px one.
        assert!((JAB - 0.3155).abs() < 1e-3);
    }

    #[test]
    fn the_rim_grows_the_arrow_by_its_width() {
        let arrow: Vec<[f64; 2]> = ARROW.iter().map(|p| [p[0] * 54.0, p[1] * 54.0]).collect();
        let rim = grown(&arrow, 3.0);
        // The straight left edge moves 3 px left.
        assert!((rim[1][0] - -3.0).abs() < 1e-9, "{rim:?}");
    }
}
