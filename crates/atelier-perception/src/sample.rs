//! The telemetry sampler (ADR 0081, 0082): the evaluator on every frame of the film, layer by
//! layer, and each layer's geometry read where its bytes are: glyphs set by `atelier-text` as
//! the renderer sets them, a mark's SVG bounds as the renderer reads them, a code-backed
//! primitive's own paths. Nothing is rendered: no GPU, no encoder.
//!
//! The evaluator runs code-backed primitives in `QuickJS`, so this module is the `eval`
//! feature's; the brain runs it in a process, natively, the same build the render runs
//! (ADR 0082).

use std::collections::BTreeMap;

use atelier_doc::{
    CameraProperty, ContentHash, Document, Id, KeyframeValue, Layer, Node, PropValue, Rational,
    Srgb, TextRole, Token, text::scalar_count,
};
use atelier_eval::{
    Content, EvalCode, EvalError, Offset, Part, Path, Seg, Transform, evaluate_layers,
};
use atelier_motion::{Channel, Param, Reading, contract};
use atelier_solver::{Curve, Solution, ms};

use crate::agent::curve_class;
use crate::telemetry::{
    Drawn, Element, Property, Sample, Shot, Source, Telemetry, TextInfo, Unmeasured, Window,
};

/// Asset bytes by content hash, each hashed on the way in: fonts for text bounds, SVGs for a
/// mark's.
#[derive(Clone, Debug, Default)]
pub struct Assets(BTreeMap<String, Vec<u8>>);

impl Assets {
    /// No assets.
    #[must_use]
    pub fn new() -> Assets {
        Assets::default()
    }

    /// Adds an asset's bytes; returns their hash, plain BLAKE3 (`spec/05` §2).
    pub fn insert(&mut self, bytes: Vec<u8>) -> String {
        let hash = blake3::hash(&bytes).to_hex().to_string();
        self.0.insert(hash.clone(), bytes);
        hash
    }

    /// An asset's bytes.
    #[must_use]
    pub fn get(&self, hash: &ContentHash) -> Option<&[u8]> {
        self.0.get(hash.as_str()).map(Vec::as_slice)
    }
}

/// A font file's family name for its licence record (`TYP-10`): the typographic family if the
/// `name` table has one, the family otherwise; `None` for bytes that are not a font.
#[must_use]
pub fn family(font: &[u8]) -> Option<String> {
    use skrifa::MetadataProvider;
    use skrifa::string::StringId;
    let font = skrifa::FontRef::new(font).ok()?;
    [StringId::TYPOGRAPHIC_FAMILY_NAME, StringId::FAMILY_NAME]
        .into_iter()
        .find_map(|id| font.localized_strings(id).english_or_first())
        .map(|name| name.chars().collect())
}

/// The film's telemetry: every layer on every frame of its span.
///
/// # Errors
///
/// The frame's own errors only (no film, a background that is not a color, a solution that
/// does not belong to the document). A layer that does not evaluate is that element's
/// [`Unmeasured`].
pub fn telemetry(
    doc: &Document,
    solution: &Solution,
    assets: &Assets,
) -> Result<Telemetry, EvalError> {
    let Some(Node::Film(film)) = doc.nodes.get("film") else {
        return Err(missing("the document has no film"));
    };
    let fps = film.fps;
    let frame_of = |anchor: &str| {
        solution
            .frame(anchor, fps)
            .ok_or_else(|| missing(&format!("no anchor {anchor}")))
    };
    let frames = (frame_of("film.start")?, frame_of("film.end")?);
    let cuts = atelier_eval::cuts(doc, solution);
    let Some(Token::Color(ground)) = doc.tokens.get(&film.background) else {
        return Err(missing("the film's background is not a color token"));
    };
    let mut elements = Vec::new();
    let mut shots = Vec::new();
    for (id, node) in &doc.nodes {
        match node {
            Node::Layer(layer) => elements.push(element(doc, solution, fps, id, layer)?),
            Node::Scene(_) => shots.push(shot(solution, fps, id)?),
            Node::Film(_) | Node::Group(_) => {}
        }
    }
    let mut geometry = Geometry::new(assets);
    let canvas = (film.canvas.width_px, film.canvas.height_px);
    for frame in frames.0..frames.1 {
        let each = evaluate_layers(doc, solution, frame, Offset::ZERO)?;
        for (z, (id, result)) in each.layers.into_iter().enumerate() {
            let Some(element) = elements.iter_mut().find(|e| e.id == id) else {
                continue;
            };
            let Ok(samples) = &mut element.track else {
                continue;
            };
            let layer = match result {
                Ok(layer) => layer,
                Err(e) => {
                    element.track = Err(Unmeasured {
                        code: e.code.as_str().to_owned(),
                        path: e.path,
                        message: e.message,
                        frame,
                    });
                    continue;
                }
            };
            let (bounds, shape) = match geometry.bounds(&layer.content, layer.transform, canvas) {
                Ok(read) => read,
                Err(why) => {
                    if element.bounds.is_ok() {
                        element.bounds = Err(Unmeasured { frame, ..why });
                    }
                    (None, 0)
                }
            };
            samples.push(Sample {
                cut: cuts.binary_search(&frame).is_ok(),
                frame,
                z: u32::try_from(z).unwrap_or(u32::MAX),
                x: layer.transform.translate[0],
                y: layer.transform.translate[1],
                scale: layer.transform.scale,
                opacity: layer.opacity,
                drawn: drawn(&layer.content),
                ink: ink(&layer.content),
                bounds: if element.bounds.is_ok() { bounds } else { None },
                shape,
            });
        }
    }
    for element in &mut elements {
        if element.bounds.is_err()
            && let Ok(samples) = &mut element.track
        {
            for s in samples.iter_mut() {
                s.bounds = None;
            }
        }
    }
    Ok(Telemetry {
        width_px: u32::try_from(film.canvas.width_px).unwrap_or(0),
        height_px: u32::try_from(film.canvas.height_px).unwrap_or(0),
        fps,
        frames,
        background: ground.srgb.clone(),
        shots,
        elements,
        cuts,
    })
}

/// A scene over its span.
fn shot(solution: &Solution, fps: atelier_doc::Fps, id: &Id) -> Result<Shot, EvalError> {
    let at = |end: &str| {
        let name = format!("{id}.{end}");
        match (solution.frame(&name, fps), solution.ms(&name)) {
            (Some(f), Some(m)) => Ok((f, m)),
            _ => Err(missing(&format!("no anchor {name}"))),
        }
    };
    let ((s, s_ms), (e, e_ms)) = (at("start")?, at("end")?);
    Ok(Shot {
        id: id.clone(),
        span: (s, e),
        span_ms: (s_ms, e_ms),
    })
}

/// The evaluator's code for a document that skipped the pipeline or a solution that is not
/// its own.
fn missing(message: &str) -> EvalError {
    EvalError {
        code: EvalCode::Inconsistent,
        path: String::new(),
        message: message.to_owned(),
    }
}

/// An element's static part: its place in the tree, its span, its reading window, its text
/// and its motion windows. Its track starts empty.
fn element(
    doc: &Document,
    solution: &Solution,
    fps: atelier_doc::Fps,
    id: &Id,
    layer: &Layer,
) -> Result<Element, EvalError> {
    let anchor = |name: String| -> Result<(i64, Rational), EvalError> {
        match (solution.frame(&name, fps), solution.ms(&name)) {
            (Some(f), Some(m)) => Ok((f, m)),
            _ => Err(missing(&format!("no anchor {name}"))),
        }
    };
    let (start, start_ms) = anchor(format!("{id}.start"))?;
    let (end, end_ms) = anchor(format!("{id}.end"))?;
    let contract = contract(layer.primitive.as_str());
    let reading = contract.and_then(|c| match &c.reading {
        Reading::Span(span) if layer.text_role == TextRole::Read => {
            let has = |slot: &str| layer.motions.contains_key(slot);
            let first = |points: &[atelier_motion::Point]| {
                points.iter().find_map(|p| p.on(id.as_str(), has))
            };
            let from = solution.frame(&first(&span.from)?, fps)?;
            let to = solution.frame(&first(&span.to)?, fps)?;
            Some((from, to))
        }
        _ => None,
    });
    let mut windows = slot_windows(doc, solution, fps, id, layer)?;
    windows.extend(keyframe_windows(doc, solution, fps, id, layer));
    windows.extend(camera_windows(doc, solution, fps));
    windows.sort_by_key(|w| (w.frames, source_key(&w.source)));
    let text = text_info(doc, layer);
    Ok(Element {
        id: id.clone(),
        primitive: layer.primitive.clone(),
        parent: layer.parent.clone(),
        group: matches!(doc.nodes.get(&layer.parent), Some(Node::Group(_)))
            .then(|| layer.parent.clone()),
        shot: shot_of(doc, id),
        text_role: layer.text_role,
        span: (start, end),
        span_ms: (start_ms, end_ms),
        reading,
        text,
        windows,
        track: Ok(Vec::new()),
        bounds: Ok(()),
    })
}

/// The windows of a layer's motion slots: the slot's anchors, its curve and the measured
/// properties its channels move (with an enum symbol's own).
fn slot_windows(
    doc: &Document,
    solution: &Solution,
    fps: atelier_doc::Fps,
    id: &Id,
    layer: &Layer,
) -> Result<Vec<Window>, EvalError> {
    let anchor = |name: String| -> Result<(i64, Rational), EvalError> {
        match (solution.frame(&name, fps), solution.ms(&name)) {
            (Some(f), Some(m)) => Ok((f, m)),
            _ => Err(missing(&format!("no anchor {name}"))),
        }
    };
    let contract = contract(layer.primitive.as_str());
    let mut windows = Vec::new();
    for (slot, motion) in &layer.motions {
        let (s, s_ms) = anchor(format!("{id}.{slot}.start"))?;
        let (e, e_ms) = anchor(format!("{id}.{slot}.end"))?;
        let ticks = |a: &str| solution.ticks(a).unwrap_or(0);
        let duration = ms(
            ticks(&format!("{id}.{slot}.end")) - ticks(&format!("{id}.{slot}.start")),
            solution.ticks_per_ms(),
        )
        .unwrap_or(Rational { num: 0, den: 1 });
        let Some(token) = doc.tokens.get(&motion.curve) else {
            continue;
        };
        let (Some(curve), Some(class)) = (Curve::of(token, duration), curve_class(token)) else {
            continue;
        };
        let mut moves = Vec::new();
        if let Some(c) = contract
            && let Some(slot_contract) = c.slots.get(slot)
        {
            let mut channels: Vec<Channel> = slot_contract.animates.values().copied().collect();
            for (param, value) in &motion.props {
                if let (Some(Param::Enum(variants)), PropValue::Enum(symbol)) =
                    (slot_contract.props.get(param), value)
                    && let Some(variant) = variants.get(symbol)
                {
                    channels.extend(variant.animates.values().copied());
                }
            }
            for channel in channels {
                moves.extend(measured(channel));
            }
        }
        moves.sort_unstable();
        moves.dedup();
        windows.push(Window {
            source: Source::Slot {
                slot: slot.clone(),
                role: motion.role,
            },
            moves,
            frames: (s, e),
            ms: (s_ms, e_ms),
            curve,
            class,
        });
    }
    Ok(windows)
}

/// The windows of a layer's keyframe segments: a keyframe reached from another on one
/// property, along its curve.
fn keyframe_windows(
    doc: &Document,
    solution: &Solution,
    fps: atelier_doc::Fps,
    id: &Id,
    layer: &Layer,
) -> Vec<Window> {
    let mut windows = Vec::new();
    for (k, key) in &layer.keyframes {
        let Some(from) = &key.from else {
            continue;
        };
        let at = |name: &Id| -> Option<(i64, i128)> {
            Some((
                solution.keyframe_frame(id.as_str(), name.as_str(), fps)?,
                solution.keyframe(id.as_str(), name.as_str())?,
            ))
        };
        let (Some((f0, t0)), Some((f1, t1))) = (at(from), at(k)) else {
            continue;
        };
        let tpm = solution.ticks_per_ms();
        let (Some(m0), Some(m1), Some(duration)) = (ms(t0, tpm), ms(t1, tpm), ms(t1 - t0, tpm))
        else {
            continue;
        };
        let Some(token) = key.curve.as_ref().and_then(|c| doc.tokens.get(c)) else {
            continue;
        };
        let (Some(curve), Some(class)) = (Curve::of(token, duration), curve_class(token)) else {
            continue;
        };
        if matches!(key.value, KeyframeValue::Token(_)) {
            continue;
        }
        let property = match key.property.as_str() {
            "x" => Property::X,
            "y" => Property::Y,
            "scale" => Property::Scale,
            // A code-backed primitive's own parameter changes what it draws.
            _ => Property::Content,
        };
        windows.push(Window {
            source: Source::Keyframes {
                property: key.property.clone(),
                from: from.clone(),
                to: k.clone(),
            },
            moves: vec![property],
            frames: (f0, f1),
            ms: (m0, m1),
            curve,
            class,
        });
    }
    windows
}

/// The windows of the film camera's segments (ADR 0096), every layer's: a camera keyframe
/// reached from another moves the frame, and with it each layer on the frame. `x` and `y` move
/// the layers' placement along their axis; `zoom` moves both and their scale.
fn camera_windows(doc: &Document, solution: &Solution, fps: atelier_doc::Fps) -> Vec<Window> {
    let Some(Node::Film(film)) = doc.nodes.get("film") else {
        return Vec::new();
    };
    let Some(camera) = &film.camera else {
        return Vec::new();
    };
    let mut windows = Vec::new();
    for (k, key) in &camera.keyframes {
        let Some(from) = &key.from else {
            continue;
        };
        let at = |name: &Id| -> Option<(i64, i128)> {
            Some((
                solution.camera_keyframe_frame(name.as_str(), fps)?,
                solution.camera_keyframe(name.as_str())?,
            ))
        };
        let (Some((f0, t0)), Some((f1, t1))) = (at(from), at(k)) else {
            continue;
        };
        let tpm = solution.ticks_per_ms();
        let (Some(m0), Some(m1), Some(duration)) = (ms(t0, tpm), ms(t1, tpm), ms(t1 - t0, tpm))
        else {
            continue;
        };
        let Some(token) = key.curve.as_ref().and_then(|c| doc.tokens.get(c)) else {
            continue;
        };
        let (Some(curve), Some(class)) = (Curve::of(token, duration), curve_class(token)) else {
            continue;
        };
        let moves = match key.property {
            CameraProperty::X => vec![Property::X],
            CameraProperty::Y => vec![Property::Y],
            CameraProperty::Zoom => vec![Property::X, Property::Y, Property::Scale],
        };
        windows.push(Window {
            source: Source::Camera {
                property: Id::new(key.property.as_str()).unwrap_or_else(|_| k.clone()),
                from: from.clone(),
                to: k.clone(),
            },
            moves,
            frames: (f0, f1),
            ms: (m0, m1),
            curve,
            class,
        });
    }
    windows
}

fn source_key(source: &Source) -> (String, String) {
    match source {
        Source::Slot { slot, .. } => (slot.as_str().to_owned(), String::new()),
        Source::Keyframes { property, to, .. } | Source::Camera { property, to, .. } => {
            (property.as_str().to_owned(), to.as_str().to_owned())
        }
    }
}

/// The measured properties a channel moves.
fn measured(channel: Channel) -> Vec<Property> {
    match channel {
        Channel::Translate => vec![Property::X, Property::Y],
        Channel::Scale => vec![Property::Scale],
        Channel::Opacity => vec![Property::Opacity],
        Channel::Content => vec![Property::Content],
        // Depth, rotation, blur, colour and masks have no evaluation meaning yet (A3.3): a
        // layer that moves them does not evaluate, and its element is unmeasured.
        Channel::Depth | Channel::Rotate | Channel::Blur | Channel::Color | Channel::Mask => {
            Vec::new()
        }
    }
}

/// The nearest scene above `id`.
fn shot_of(doc: &Document, id: &Id) -> Option<Id> {
    let mut at = doc.nodes.get(id)?.parent()?;
    loop {
        match doc.nodes.get(at)? {
            Node::Scene(_) => return Some(at.clone()),
            node => at = node.parent()?,
        }
    }
}

/// A text layer's words and style: `text@1`'s `text` in its `style` token.
fn text_info(doc: &Document, layer: &Layer) -> Option<TextInfo> {
    let (Some(PropValue::Text(text)), Some(PropValue::Token(style))) =
        (layer.props.get("text"), layer.props.get("style"))
    else {
        return None;
    };
    let Some(Token::Type(t)) = doc.tokens.get(style) else {
        return None;
    };
    Some(TextInfo {
        text: text.as_str().to_owned(),
        chars: scalar_count(text.as_str()),
        size_px: t.size_px,
        weight: t.weight,
    })
}

fn drawn(content: &Content) -> Drawn {
    match content {
        Content::Nothing => Drawn::Nothing,
        Content::Fill { .. } => Drawn::Fill,
        Content::Shape { .. } => Drawn::Shape,
        Content::Text { .. } => Drawn::Text,
        Content::Vector { .. } => Drawn::Vector,
        Content::Shader { .. } => Drawn::Shader,
        Content::Drawing(_) => Drawn::Drawing,
    }
}

fn ink(content: &Content) -> Option<Srgb> {
    match content {
        Content::Fill { color }
        | Content::Shape { color, .. }
        | Content::Text { color, .. }
        | Content::Vector { color, .. } => Some(color.clone()),
        // A drawing's parts each have their own paint (ADR 0086): no single ink.
        Content::Nothing | Content::Shader { .. } | Content::Drawing(_) => None,
    }
}

/// A text as set: its words, its style and language, its scale's bits.
type TextKey = (String, String, u64);

/// A geometry read, or why not.
type Read<T> = Result<T, Unmeasured>;

/// The geometry reader: text set once per text, style and scale, a shape's bounds once per
/// asset.
struct Geometry<'a> {
    assets: &'a Assets,
    texts: BTreeMap<TextKey, Read<Option<[f64; 4]>>>,
    shapes: BTreeMap<String, Read<[f64; 4]>>,
}

impl<'a> Geometry<'a> {
    fn new(assets: &'a Assets) -> Geometry<'a> {
        Geometry {
            assets,
            texts: BTreeMap::new(),
            shapes: BTreeMap::new(),
        }
    }

    /// The content's bounds on the canvas and the fingerprint of its geometry in its own
    /// coordinates.
    fn bounds(
        &mut self,
        content: &Content,
        place: Transform,
        (width, height): (i64, i64),
    ) -> Result<(Option<[f64; 4]>, u64), Unmeasured> {
        #[expect(
            clippy::cast_precision_loss,
            reason = "canvas sides are far below 2^53"
        )]
        let canvas = [0.0, 0.0, width as f64, height as f64];
        let mut print = Print::new();
        let at = |p: [f64; 2]| {
            [
                place.translate[0] + place.scale * p[0],
                place.translate[1] + place.scale * p[1],
            ]
        };
        let bounds = match content {
            Content::Nothing => None,
            Content::Fill { .. } => {
                print.text("fill");
                Some(canvas)
            }
            Content::Shader {
                program, values, ..
            } => {
                print.text(program);
                print.text(&format!("{values:?}"));
                Some(canvas)
            }
            Content::Vector { paths, .. } => {
                for path in paths {
                    for seg in &path.segs {
                        print.seg(seg);
                    }
                }
                ink_of_paths(paths).map(|[x0, y0, x1, y1]| {
                    let (a, b) = (at([x0, y0]), at([x1, y1]));
                    [
                        a[0].min(b[0]),
                        a[1].min(b[1]),
                        a[0].max(b[0]),
                        a[1].max(b[1]),
                    ]
                })
            }
            Content::Shape {
                asset, extent_px, ..
            } => {
                print.text(asset.as_str());
                print.int(*extent_px);
                let b = self.shape(asset)?;
                #[expect(clippy::cast_precision_loss, reason = "px values are far below 2^53")]
                let extent = *extent_px as f64;
                // The renderer centers the shape on the origin at `extent` px, then places it.
                let side = (b[2] - b[0]).max(b[3] - b[1]);
                let factor = place.scale * extent / side;
                let center = [f64::midpoint(b[0], b[2]), f64::midpoint(b[1], b[3])];
                let offset = [
                    place.translate[0] - factor * center[0],
                    place.translate[1] - factor * center[1],
                ];
                Some([
                    factor * b[0] + offset[0],
                    factor * b[1] + offset[1],
                    factor * b[2] + offset[0],
                    factor * b[3] + offset[1],
                ])
            }
            Content::Text {
                text,
                language,
                style,
                align,
                ..
            } => {
                print.text(text);
                print.text(style.font.as_str());
                print.int(style.size_px);
                print.int(style.weight);
                print.int(style.tracking_milli_em);
                print.int(style.line_height_milli);
                print.text(&format!("{align:?}"));
                let local = self.text(text, language.as_str(), style, *align, place.scale)?;
                local.map(|[x0, y0, x1, y1]| {
                    [
                        place.translate[0] + x0,
                        place.translate[1] + y0,
                        place.translate[0] + x1,
                        place.translate[1] + y1,
                    ]
                })
            }
            Content::Drawing(parts) => self.drawing(parts, place, &mut print)?,
        };
        Ok((bounds, print.finish()))
    }

    /// A drawing's bounds: the union of its parts', paths as a vector's and a label as a text set
    /// at its anchor in the layer's coordinates (ADR 0086).
    fn drawing(
        &mut self,
        parts: &[Part],
        place: Transform,
        print: &mut Print,
    ) -> Result<Option<[f64; 4]>, Unmeasured> {
        let at = |p: [f64; 2]| {
            [
                place.translate[0] + place.scale * p[0],
                place.translate[1] + place.scale * p[1],
            ]
        };
        // The union of the parts: paths as a vector's, a label as a text set at its
        // anchor in the layer's coordinates (ADR 0086).
        let mut all: Option<[f64; 4]> = None;
        for part in parts {
            let bounds = match part {
                Part::Paths { paths, .. } => {
                    for path in paths {
                        for seg in &path.segs {
                            print.seg(seg);
                        }
                    }
                    ink_of_paths(paths).map(|[x0, y0, x1, y1]| {
                        let (p, q) = (at([x0, y0]), at([x1, y1]));
                        [
                            p[0].min(q[0]),
                            p[1].min(q[1]),
                            p[0].max(q[0]),
                            p[1].max(q[1]),
                        ]
                    })
                }
                Part::Text {
                    text,
                    language,
                    style,
                    align,
                    at: anchor,
                    backing,
                    ..
                } => {
                    print.text(text);
                    print.text(style.font.as_str());
                    print.int(style.size_px);
                    print.int(style.weight);
                    print.int(style.tracking_milli_em);
                    print.int(style.line_height_milli);
                    print.text(&format!("{align:?}"));
                    print.text(&format!("{anchor:?}"));
                    let origin = at(*anchor);
                    // The backing pill reaches `pad` past the line on each side; its
                    // height sits around the line where it is drawn and is not measured
                    // here.
                    let pad = backing.as_ref().map_or(0.0, |b| b.pad * place.scale);
                    self.text(text, language.as_str(), style, *align, place.scale)?
                        .map(|[x0, y0, x1, y1]| {
                            [
                                origin[0] + x0 - pad,
                                origin[1] + y0,
                                origin[0] + x1 + pad,
                                origin[1] + y1,
                            ]
                        })
                }
            };
            all = match (all, bounds) {
                (Some(a), Some(b)) => Some([
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]),
                (a, None) => a,
                (None, b) => b,
            };
        }
        Ok(all)
    }

    fn shape(&mut self, asset: &ContentHash) -> Result<[f64; 4], Unmeasured> {
        let assets = self.assets;
        self.shapes
            .entry(asset.as_str().to_owned())
            .or_insert_with(|| {
                let path = format!("assets/{}", asset.as_str());
                let bytes = assets.get(asset).ok_or_else(|| {
                    unread(
                        "asset_bytes",
                        &path,
                        "the shape's bytes are not supplied to telemetry",
                    )
                })?;
                let tree =
                    usvg::Tree::from_data(bytes, &usvg::Options::default()).map_err(|e| {
                        unread(
                            "unsupported_vector",
                            &path,
                            &format!("the SVG does not parse: {e}"),
                        )
                    })?;
                let b = tree.root().abs_bounding_box();
                let bounds = [b.left(), b.top(), b.right(), b.bottom()].map(f64::from);
                if bounds[2] <= bounds[0] && bounds[3] <= bounds[1] {
                    return Err(unread(
                        "unsupported_vector",
                        &path,
                        "the SVG's geometry has no extent",
                    ));
                }
                Ok(bounds)
            })
            .clone()
    }

    /// The ink of a text set as the renderer sets it, relative to its anchor, at `scale`.
    fn text(
        &mut self,
        text: &str,
        language: &str,
        style: &atelier_eval::TypeSpec,
        align: atelier_eval::Align,
        scale: f64,
    ) -> Result<Option<[f64; 4]>, Unmeasured> {
        let key = (
            text.to_owned(),
            format!(
                "{} {} {} {} {} {align:?} {language}",
                style.font.as_str(),
                style.size_px,
                style.weight,
                style.tracking_milli_em,
                style.line_height_milli
            ),
            scale.to_bits(),
        );
        let assets = self.assets;
        self.texts
            .entry(key)
            .or_insert_with(|| {
                let path = format!("assets/{}", style.font.as_str());
                let bytes = assets.get(&style.font).ok_or_else(|| {
                    unread(
                        "asset_bytes",
                        &path,
                        "the font's bytes are not supplied to telemetry",
                    )
                })?;
                #[expect(clippy::cast_precision_loss, reason = "px values are far below 2^53")]
                let size_px = style.size_px as f64;
                let block = atelier_text::set(
                    bytes,
                    &atelier_text::Setting {
                        text,
                        language,
                        size_px,
                        weight: style.weight,
                        tracking_milli_em: style.tracking_milli_em,
                        line_height_milli: style.line_height_milli,
                        align: match align {
                            atelier_eval::Align::Start => atelier_text::Align::Start,
                            atelier_eval::Align::Center => atelier_text::Align::Center,
                            atelier_eval::Align::End => atelier_text::Align::End,
                        },
                        optical_px: size_px * scale,
                    },
                )
                .map_err(|e| unread(e.code.as_str(), &path, &e.message))?;
                // As the renderer places a glyph: its origin scaled, its contour by
                // scale · block.scale with y flipped.
                let k = scale * block.scale;
                let mut out: Option<[f64; 4]> = None;
                for glyph in &block.glyphs {
                    let Some(outline) = block.outlines.get(&glyph.id) else {
                        continue;
                    };
                    let Some([x0, y0, x1, y1]) = ink_of_outline(outline) else {
                        continue;
                    };
                    let [ox, oy] = glyph.origin;
                    let g = [
                        scale * ox + k * x0,
                        scale * oy - k * y1,
                        scale * ox + k * x1,
                        scale * oy - k * y0,
                    ];
                    out = Some(match out {
                        None => g,
                        Some(b) => [
                            b[0].min(g[0]),
                            b[1].min(g[1]),
                            b[2].max(g[2]),
                            b[3].max(g[3]),
                        ],
                    });
                }
                Ok(out)
            })
            .clone()
    }
}

fn unread(code: &str, path: &str, message: &str) -> Unmeasured {
    Unmeasured {
        code: code.to_owned(),
        path: path.to_owned(),
        message: message.to_owned(),
        frame: 0,
    }
}

/// The exact bounds of a glyph's contours, font units, y up.
fn ink_of_outline(outline: &[atelier_text::Seg]) -> Option<[f64; 4]> {
    let mut b = Bounds::new();
    let mut pen = [0.0, 0.0];
    for seg in outline {
        match *seg {
            atelier_text::Seg::Move(p) | atelier_text::Seg::Line(p) => {
                b.point(p);
                pen = p;
            }
            atelier_text::Seg::Quad(c, p) => {
                b.quad(pen, c, p);
                pen = p;
            }
            atelier_text::Seg::Cubic(c1, c2, p) => {
                b.cubic(pen, c1, c2, p);
                pen = p;
            }
            atelier_text::Seg::Close => {}
        }
    }
    b.finish()
}

/// The exact bounds of a code-backed primitive's paths, in its own coordinates.
fn ink_of_paths(paths: &[Path]) -> Option<[f64; 4]> {
    let mut b = Bounds::new();
    for path in paths {
        let mut pen = [0.0, 0.0];
        for seg in &path.segs {
            match *seg {
                Seg::Move(p) | Seg::Line(p) => {
                    b.point(p);
                    pen = p;
                }
                Seg::Quad([c, p]) => {
                    b.quad(pen, c, p);
                    pen = p;
                }
                Seg::Cubic([c1, c2, p]) => {
                    b.cubic(pen, c1, c2, p);
                    pen = p;
                }
                Seg::Close => {}
            }
        }
    }
    b.finish()
}

/// Bounds of points and curves, at the curves' extrema: a curve's control points lie outside
/// its ink.
pub(crate) struct Bounds(Option<[f64; 4]>);

impl Bounds {
    pub(crate) fn new() -> Bounds {
        Bounds(None)
    }

    pub(crate) fn point(&mut self, p: [f64; 2]) {
        self.0 = Some(match self.0 {
            None => [p[0], p[1], p[0], p[1]],
            Some(b) => [
                b[0].min(p[0]),
                b[1].min(p[1]),
                b[2].max(p[0]),
                b[3].max(p[1]),
            ],
        });
    }

    /// A quadratic's end and its extremum on each axis: `t = (p0 − p1) / (p0 − 2p1 + p2)`.
    pub(crate) fn quad(&mut self, p0: [f64; 2], p1: [f64; 2], p2: [f64; 2]) {
        self.point(p2);
        for axis in 0..2 {
            let d = p0[axis] - 2.0 * p1[axis] + p2[axis];
            if d == 0.0 {
                continue;
            }
            let t = (p0[axis] - p1[axis]) / d;
            if t > 0.0 && t < 1.0 {
                let r = 1.0 - t;
                let at = |i: usize| r * r * p0[i] + 2.0 * r * t * p1[i] + t * t * p2[i];
                self.point([at(0), at(1)]);
            }
        }
    }

    /// A cubic's end and its extrema: the roots in (0, 1) of its derivative,
    /// `a t² + b t + c` with `a = p3 − 3p2 + 3p1 − p0`, `b = 2(p2 − 2p1 + p0)`, `c = p1 − p0`.
    pub(crate) fn cubic(&mut self, p0: [f64; 2], p1: [f64; 2], p2: [f64; 2], p3: [f64; 2]) {
        self.point(p3);
        let at = |t: f64| {
            let r = 1.0 - t;
            let f = |i: usize| {
                r * r * r * p0[i]
                    + 3.0 * r * r * t * p1[i]
                    + 3.0 * r * t * t * p2[i]
                    + t * t * t * p3[i]
            };
            [f(0), f(1)]
        };
        for axis in 0..2 {
            let a = p3[axis] - 3.0 * p2[axis] + 3.0 * p1[axis] - p0[axis];
            let b = 2.0 * (p2[axis] - 2.0 * p1[axis] + p0[axis]);
            let c = p1[axis] - p0[axis];
            let mut roots = Vec::new();
            if a == 0.0 {
                if b != 0.0 {
                    roots.push(-c / b);
                }
            } else {
                let disc = b * b - 4.0 * a * c;
                if disc >= 0.0 {
                    let s = disc.sqrt();
                    roots.push((-b + s) / (2.0 * a));
                    roots.push((-b - s) / (2.0 * a));
                }
            }
            for t in roots {
                if t > 0.0 && t < 1.0 {
                    self.point(at(t));
                }
            }
        }
    }

    pub(crate) fn finish(self) -> Option<[f64; 4]> {
        self.0
    }
}

/// FNV-1a over the geometry's words and bits: whether the content changed, never what it is.
struct Print(u64);

impl Print {
    fn new() -> Print {
        Print(0xcbf2_9ce4_8422_2325)
    }

    fn bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn text(&mut self, s: &str) {
        self.bytes(s.as_bytes());
        self.bytes(&[0]);
    }

    fn int(&mut self, n: i64) {
        self.bytes(&n.to_le_bytes());
    }

    fn real(&mut self, v: f64) {
        self.bytes(&v.to_bits().to_le_bytes());
    }

    fn seg(&mut self, seg: &Seg) {
        match *seg {
            Seg::Move(p) => {
                self.text("M");
                self.real(p[0]);
                self.real(p[1]);
            }
            Seg::Line(p) => {
                self.text("L");
                self.real(p[0]);
                self.real(p[1]);
            }
            Seg::Quad(ps) => {
                self.text("Q");
                for p in ps {
                    self.real(p[0]);
                    self.real(p[1]);
                }
            }
            Seg::Cubic(ps) => {
                self.text("C");
                for p in ps {
                    self.real(p[0]);
                    self.real(p[1]);
                }
            }
            Seg::Close => self.text("Z"),
        }
    }

    fn finish(self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_bounds_are_their_extrema_not_their_controls() {
        // A quadratic arch from (0, 0) to (2, 0) through control (1, 2) peaks at y = 1.
        let mut b = Bounds::new();
        b.point([0.0, 0.0]);
        b.quad([0.0, 0.0], [1.0, 2.0], [2.0, 0.0]);
        assert_eq!(b.finish(), Some([0.0, 0.0, 2.0, 1.0]));
        // A cubic with controls at y = 4 peaks at y = 3 (t = 1/2: 3·¼·4·2·½… = 3).
        let mut b = Bounds::new();
        b.point([0.0, 0.0]);
        b.cubic([0.0, 0.0], [0.0, 4.0], [3.0, 4.0], [3.0, 0.0]);
        let [x0, y0, x1, y1] = b.finish().unwrap_or_default();
        assert_eq!((x0, y0, x1), (0.0, 0.0, 3.0));
        assert!((y1 - 3.0).abs() < 1e-12, "{y1}");
    }
}
