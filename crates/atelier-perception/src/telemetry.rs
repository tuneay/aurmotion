//! Motion telemetry (A3.2, ADR 0081): every element of the film on every frame of its span,
//! without rendering: where it is, how large, how opaque, its screen bounds, whether it is
//! seen and where it sits in the paint order; beside it the motion windows the solution gives
//! it. The analyzer ([`crate::analyze`]) and the L1 rules ([`crate::rules`]) read nothing else.
//!
//! These types carry no evaluator: the sampler that fills them is [`crate::sample`] (the `eval`
//! feature, ADR 0082). What the engine cannot evaluate yet is named, never written as 0: an
//! element whose layer does not evaluate has [`Element::track`] = `Err`, an element whose
//! geometry cannot be read has [`Element::bounds`] = `Err`.

use atelier_doc::{Fps, Id, PrimitiveRef, Rational, Role, Srgb, TextRole};
use atelier_solver::Curve;

use crate::agent::CurveClass;

/// The film's telemetry.
#[derive(Clone, Debug, PartialEq)]
pub struct Telemetry {
    /// Canvas width in design pixels.
    pub width_px: u32,
    /// Canvas height in design pixels.
    pub height_px: u32,
    /// The film's frame rate.
    pub fps: Fps,
    /// The film's frames, `[first, last)`.
    pub frames: (i64, i64),
    /// The canvas's ground.
    pub background: Srgb,
    /// Every scene of the document, in id order: the shots motion specs are written for.
    pub shots: Vec<Shot>,
    /// Every layer of the document, in id order.
    pub elements: Vec<Element>,
    /// The frames the film's camera cuts on, in order (ADR 0096): the framing changes from the
    /// frame before, so no motion is read across them.
    pub cuts: Vec<i64>,
}

/// A scene over its span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shot {
    /// The scene's node id.
    pub id: Id,
    /// Its frames, `[start, end)`.
    pub span: (i64, i64),
    /// The same in film milliseconds, exact.
    pub span_ms: (Rational, Rational),
}

/// One layer over its span.
#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    /// The layer's node id.
    pub id: Id,
    /// Its primitive.
    pub primitive: PrimitiveRef,
    /// The node it hangs from.
    pub parent: Id,
    /// That node, if it is a group: one group's members move as one (`HRK-01`).
    pub group: Option<Id>,
    /// The nearest scene above it, if any: the shot its motion spec belongs to.
    pub shot: Option<Id>,
    /// Whether its text is read, texture or none.
    pub text_role: TextRole,
    /// The frames it is in, `[start, end)`.
    pub span: (i64, i64),
    /// The same in film milliseconds, exact.
    pub span_ms: (Rational, Rational),
    /// The contract's reading window in frames, `[from, to)`, for a `span` reading of a read
    /// text (`spec/03` §4, R10).
    pub reading: Option<(i64, i64)>,
    /// Its text, for a layer that sets text: what is read.
    pub text: Option<TextInfo>,
    /// Its motion windows: slots and keyframe segments, in start order.
    pub windows: Vec<Window>,
    /// One sample per frame of the span, or why the layer does not evaluate.
    pub track: Result<Vec<Sample>, Unmeasured>,
    /// `Ok` when every sample's bounds were read; why not otherwise (the samples then carry
    /// no bounds).
    pub bounds: Result<(), Unmeasured>,
}

/// A text layer's words and style, as read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextInfo {
    /// The text; U+000A breaks a line.
    pub text: String,
    /// Unicode scalar values, spaces included (`TYP-01`).
    pub chars: usize,
    /// The em size in design pixels, before the layer's scale.
    pub size_px: i64,
    /// The `wght` axis value.
    pub weight: i64,
}

/// Where a motion window comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// A motion slot of the layer.
    Slot {
        /// The slot.
        slot: Id,
        /// Its role.
        role: Role,
    },
    /// Two hand-pinned keyframes on one property, the second reached from the first.
    Keyframes {
        /// The property.
        property: Id,
        /// The keyframe it leaves.
        from: Id,
        /// The keyframe it reaches.
        to: Id,
    },
    /// Two keyframes of the film's camera on one property (ADR 0096): the frame moves, and
    /// every layer on it with the frame. Telemetry is the eye's: positions are on the frame.
    Camera {
        /// `x`, `y` or `zoom`.
        property: Id,
        /// The keyframe it leaves.
        from: Id,
        /// The keyframe it reaches.
        to: Id,
    },
}

/// One motion window: when a slot or a keyframe segment runs, on which curve, and which
/// measured properties it may move.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    /// The slot or the keyframes.
    pub source: Source,
    /// The measured properties it may move: `x`, `y`, `scale`, `opacity`, `content`.
    pub moves: Vec<Property>,
    /// Its frames, `[start, end]`.
    pub frames: (i64, i64),
    /// Its start and end in film milliseconds, exact.
    pub ms: (Rational, Rational),
    /// The curve, as the evaluator reads it.
    pub curve: Curve,
    /// The curve's token, in the motion spec's words.
    pub class: CurveClass,
}

/// A measured property.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Property {
    /// The x of the layer's placement, design pixels.
    X,
    /// The y of the layer's placement, design pixels.
    Y,
    /// The layer's uniform scale.
    Scale,
    /// The layer's opacity, 0–1.
    Opacity,
    /// What it draws: the word, a code-backed primitive's paths.
    Content,
}

impl Property {
    /// Every measured property, in the order reports list them.
    pub const ALL: [Property; 5] = [
        Property::X,
        Property::Y,
        Property::Scale,
        Property::Opacity,
        Property::Content,
    ];

    /// The document's name for it (`MotionEvent::property`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Property::X => "x",
            Property::Y => "y",
            Property::Scale => "scale",
            Property::Opacity => "opacity",
            Property::Content => "content",
        }
    }

    /// Whether it moves the layer in the plane (`HRK-01`, `HRK-14`).
    #[must_use]
    pub fn spatial(self) -> bool {
        matches!(self, Property::X | Property::Y | Property::Scale)
    }
}

/// What a layer draws, by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawn {
    /// Nothing this frame.
    Nothing,
    /// The whole canvas in one color (`solid@1`).
    Fill,
    /// A vector asset (`mark@1`).
    Shape,
    /// Set text.
    Text,
    /// A code-backed primitive's paths.
    Vector,
    /// A shader over the whole canvas: its pixels are its code's (ADR 0071).
    Shader,
    /// Filled paths and labels in several inks under one transform (`cursor@1`, ADR 0086).
    Drawing,
}

/// One frame of one layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    /// The frame.
    pub frame: i64,
    /// Its place in the frame's paint order, 0 at the bottom.
    pub z: u32,
    /// The placement's x, design pixels.
    pub x: f64,
    /// The placement's y, design pixels.
    pub y: f64,
    /// The uniform scale.
    pub scale: f64,
    /// The opacity, 0–1.
    pub opacity: f64,
    /// What it draws.
    pub drawn: Drawn,
    /// The ink, for content drawn in one color.
    pub ink: Option<Srgb>,
    /// The drawn geometry's bounds on the canvas, `[x0, y0, x1, y1]`: the ink of glyphs and
    /// paths, exact at their curves' extrema; the whole canvas for a fill or a shader.
    pub bounds: Option<[f64; 4]>,
    /// A fingerprint of the drawn geometry in the layer's own coordinates: it changes when the
    /// content does (a word, a path), not when the layer only moves.
    pub shape: u64,
    /// The film's camera cut onto this frame (ADR 0096): it does not follow the frame before.
    pub cut: bool,
}

impl Sample {
    /// Seen on this frame: something drawn, at some opacity.
    #[must_use]
    pub fn visible(&self) -> bool {
        self.opacity > 0.0 && !matches!(self.drawn, Drawn::Nothing)
    }

    /// A measured property's value.
    #[must_use]
    pub fn value(&self, property: Property) -> f64 {
        match property {
            Property::X => self.x,
            Property::Y => self.y,
            Property::Scale => self.scale,
            Property::Opacity => self.opacity,
            #[expect(
                clippy::cast_precision_loss,
                reason = "a fingerprint compared for change only"
            )]
            Property::Content => self.shape as f64,
        }
    }
}

/// Why something was not measured: the engine's code, its document path and its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unmeasured {
    /// The coded reason: an evaluator code (`unsupported_channel`), a text code
    /// (`missing_glyph`) or the sampler's own (`asset_bytes`).
    pub code: String,
    /// Where, as a document path.
    pub path: String,
    /// For people.
    pub message: String,
    /// The first frame it stopped.
    pub frame: i64,
}

impl Element {
    /// The samples, if the layer evaluates.
    #[must_use]
    pub fn samples(&self) -> Option<&[Sample]> {
        self.track.as_deref().ok()
    }

    /// The sample at `frame`, if the layer evaluates and is in its span then.
    #[must_use]
    pub fn at(&self, frame: i64) -> Option<&Sample> {
        let samples = self.samples()?;
        let i = usize::try_from(frame.checked_sub(self.span.0)?).ok()?;
        samples.get(i)
    }
}

impl Telemetry {
    /// A frame's start in film milliseconds, exact: `frame · 1000 · den / num`.
    #[must_use]
    pub fn ms(&self, frame: i64) -> Rational {
        crate::agent::rational(
            i128::from(frame) * 1000 * i128::from(self.fps.den),
            i128::from(self.fps.num),
        )
    }

    /// Frames per second, as a real number.
    #[must_use]
    pub fn rate(&self) -> f64 {
        #[expect(clippy::cast_precision_loss, reason = "frame rates are small integers")]
        let r = self.fps.num as f64 / self.fps.den as f64;
        r
    }

    /// The element `id`.
    #[must_use]
    pub fn element(&self, id: &str) -> Option<&Element> {
        self.elements.iter().find(|e| e.id.as_str() == id)
    }

    /// One design pixel in 1080p pixels: the research table's pixel thresholds are written at
    /// 1080p (`HRK-16`, `TYP-06`).
    #[must_use]
    pub fn px_1080(&self) -> f64 {
        1080.0 / f64::from(self.height_px)
    }
}
