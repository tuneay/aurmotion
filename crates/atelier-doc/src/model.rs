//! The intent document's types (`spec/02`; constraints `spec/03` §3).
//!
//! Records reject unknown fields; nothing has a default; absence is the only "none".
//! Tagged unions are read through [`crate::de::tagged`]; everything else derives.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use crate::de::{self, DeError, coded, from_value, no_fields};
use crate::error::Code;
use crate::scalar::{
    Anchor, ContentHash, Description, Id, Language, Order, Path, PrimitiveRef, Source, SpaceAnchor,
    Srgb, Text, TokenId,
};

/// The schema version this crate writes: the current one (`spec/05` §3.5).
pub const SCHEMA: i64 = 3;

/// Every schema version this crate reads (`spec/05` §3.3, §3.5).
pub const SCHEMAS: [i64; 3] = [1, 2, 3];

/// The root record (`spec/02` §0).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// Schema version: `1`, `2` or `3`.
    pub schema: i64,
    /// Nodes, flat; the tree is built by `parent`.
    pub nodes: BTreeMap<Id, Node>,
    /// Explicit constraints.
    pub constraints: BTreeMap<Id, Constraint>,
    /// The values of every token the document uses.
    pub tokens: BTreeMap<TokenId, Token>,
    /// Asset slots and content hashes.
    pub assets: BTreeMap<Id, Asset>,
    /// "Do not touch" locks.
    pub locks: BTreeMap<Id, Lock>,
}

/// A node of the tree (`spec/02` §1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Node {
    /// The root, always id `film`.
    Film(Film),
    /// A shot.
    Scene(Scene),
    /// A time and arrangement container.
    Group(Group),
    /// An instance of a primitive.
    Layer(Layer),
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Node, D::Error> {
        de::tagged(
            d,
            "kind",
            None,
            &["film", "scene", "group", "layer"],
            |kind, rest| match kind {
                "film" => from_value(rest).map(Node::Film),
                "scene" => from_value(rest).map(Node::Scene),
                "group" => from_value(rest).map(Node::Group),
                _ => from_value(rest).map(Node::Layer),
            },
        )
    }
}

impl Node {
    /// The parent, for every node but the root.
    #[must_use]
    pub fn parent(&self) -> Option<&Id> {
        match self {
            Node::Film(_) => None,
            Node::Scene(n) => Some(&n.parent),
            Node::Group(n) => Some(&n.parent),
            Node::Layer(n) => Some(&n.parent),
        }
    }

    /// The sibling order, for every node but the root.
    #[must_use]
    pub fn order(&self) -> Option<&Order> {
        match self {
            Node::Film(_) => None,
            Node::Scene(n) => Some(&n.order),
            Node::Group(n) => Some(&n.order),
            Node::Layer(n) => Some(&n.order),
        }
    }

    /// The time size.
    #[must_use]
    pub fn timing(&self) -> &Timing {
        match self {
            Node::Film(n) => &n.timing,
            Node::Scene(n) => &n.timing,
            Node::Group(n) => &n.timing,
            Node::Layer(n) => &n.timing,
        }
    }

    /// The arrangement of a container; `None` for a layer.
    #[must_use]
    pub fn arrange(&self) -> Option<Arrange> {
        match self {
            Node::Film(n) => Some(n.arrange),
            Node::Scene(n) => Some(n.arrange),
            Node::Group(n) => Some(n.arrange),
            Node::Layer(_) => None,
        }
    }

    /// The kind as the document writes it.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Node::Film(_) => "film",
            Node::Scene(_) => "scene",
            Node::Group(_) => "group",
            Node::Layer(_) => "layer",
        }
    }
}

/// The root node (`spec/02` §1.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Film {
    /// Feature film or brand film.
    pub genre: Genre,
    /// "The user does X, the product changes Y, Z happens."
    pub narrative_contract: Description,
    /// The language the film's text is set in (`spec/02` §1.1).
    pub language: Language,
    /// The design canvas.
    pub canvas: Canvas,
    /// The master frame rate.
    pub fps: Fps,
    /// The canvas ground: a color token.
    pub background: TokenId,
    /// The beat grid; without it, beat durations and `snap` are not allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tempo: Option<Tempo>,
    /// The shutter (schema 2); without it, the shutter is closed: no motion blur.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shutter: Option<Shutter>,
    /// Film-wide grain (schema 2); without it, no grain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grain: Option<Grain>,
    /// The film's camera (schema 3); without it, the frame is the canvas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camera: Option<Camera>,
    /// `hug` or `fixed`.
    pub timing: Timing,
    /// How the children are laid out in time.
    pub arrange: Arrange,
}

/// Feature films show the real interface; brand films show its metaphor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Genre {
    /// A feature film.
    Feature,
    /// A brand film.
    Brand,
}

/// The design canvas in design pixels; each side 16–16 384.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Canvas {
    /// Width.
    pub width_px: i64,
    /// Height.
    pub height_px: i64,
}

/// A frame rate `num/den`, in lowest terms; `den` is 1 or 1001.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fps {
    /// Numerator.
    pub num: i64,
    /// Denominator.
    pub den: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FpsFields {
    num: i64,
    den: i64,
}

impl<'de> Deserialize<'de> for Fps {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Fps, D::Error> {
        let FpsFields { num, den } = FpsFields::deserialize(d)?;
        if !reduced(num, den) {
            return Err(coded(
                Code::NotReduced,
                format_args!("{num}/{den} is not in lowest terms"),
            ));
        }
        Ok(Fps { num, den })
    }
}

/// The beat grid (`spec/02` §1.1, `spec/03` §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Tempo {
    /// Thousandths of a BPM, 20 000–400 000.
    pub bpm_milli: i64,
    /// The film time of a downbeat, |n| ≤ 3 600 000.
    pub origin_ms: i64,
    /// Beats in a bar, 1–16.
    pub beats_per_bar: i64,
}

/// The shutter (`spec/02` §1.1, schema 2): open for `angle / 360°` of a frame, centered on the
/// frame's instant (ADR 0070).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Shutter {
    /// The angle in thousandths of a degree, 1–360 000; 180° is 180 000.
    pub angle_mdeg: i64,
}

/// Film-wide grain (`spec/02` §1.1, schema 2). The grain model's measured constants are the
/// engine's (ADR 0049); the document holds the film's strength and seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Grain {
    /// σ at mid grey in thousandths of an 8-bit code, 1–3 800.
    pub sigma_milli: i64,
    /// The seed, 0–4 294 967 295; with the frame number, the grain's only randomness.
    pub seed: i64,
}

/// The film's camera (`spec/02` §1.1, schema 3): its framing over the film, hand-pinned like a
/// layer's properties. A property without keyframes rests: the frame's center on the canvas's,
/// zoom 1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Camera {
    /// Keyframes on `x`, `y` and `zoom`; a cut is one without `from` after another on its
    /// property.
    pub keyframes: BTreeMap<Id, CameraKeyframe>,
}

/// A keyframe of the film's camera (`spec/02` §1.1): a layer keyframe's fields on one of the
/// camera's three properties.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CameraKeyframe {
    /// What it frames.
    pub property: CameraProperty,
    /// The instant: an anchor plus an offset.
    pub at: KeyframeAt,
    /// `px` for `x` and `y`, `milli` for `zoom`.
    pub value: KeyframeValue,
    /// The previous keyframe of the same property, if the framing travels from it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Id>,
    /// The curve from `from`; required with `from`, forbidden without; never a spring.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve: Option<TokenId>,
}

/// What a camera keyframe frames.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum CameraProperty {
    /// The design point at the frame's center, x.
    X,
    /// The design point at the frame's center, y.
    Y,
    /// How large the design plane shows, in thousandths: 1000 shows it as designed.
    Zoom,
}

impl CameraProperty {
    /// Its name in the document.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            CameraProperty::X => "x",
            CameraProperty::Y => "y",
            CameraProperty::Zoom => "zoom",
        }
    }
}

/// A shot (`spec/02` §1.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    /// `film` or a group; no ancestor is a scene.
    pub parent: Id,
    /// Sibling order.
    pub order: Order,
    /// Why the shot exists.
    pub intent: Description,
    /// The product truth the shot shows.
    pub product_truth: Description,
    /// The interface source asset of a shot that shows an interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui_source: Option<Id>,
    /// The transition from the previous sibling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition_in: Option<Transition>,
    /// The time size.
    pub timing: Timing,
    /// How the children are laid out in time.
    pub arrange: Arrange,
}

/// A time and arrangement container (`spec/02` §1.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Group {
    /// `film`, a scene or a group.
    pub parent: Id,
    /// Sibling order.
    pub order: Order,
    /// The time size.
    pub timing: Timing,
    /// How the children are laid out in time.
    pub arrange: Arrange,
}

/// An instance of a primitive (`spec/02` §1.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    /// `film`, a scene or a group.
    pub parent: Id,
    /// Sibling order.
    pub order: Order,
    /// The primitive at an immutable version.
    #[serde(rename = "use")]
    pub primitive: PrimitiveRef,
    /// Whether the text is read, texture, or there is none.
    pub text_role: TextRole,
    /// The time size.
    pub timing: Timing,
    /// The primitive's parameters.
    pub props: BTreeMap<Id, PropValue>,
    /// Motion intents, keyed by the primitive's motion slot.
    pub motions: BTreeMap<Id, Motion>,
    /// Hand-pinned keyframes.
    pub keyframes: BTreeMap<Id, Keyframe>,
    /// How far behind the design plane it sits, in thousandths of the camera's distance at
    /// rest (schema 3); without it, on the design plane. Only the film's camera reads it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth_milli: Option<i64>,
}

/// What a layer's text is for (TYP-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TextRole {
    /// Text that is meant to be read; subject to reading time.
    Read,
    /// Texture text: streaming answers, status strips, code.
    Texture,
    /// No text.
    #[serde(rename = "none")]
    NoText,
}

/// The time size: "Auto Layout for time" (`spec/02` §2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum Timing {
    /// The duration comes from the content and the constraints.
    Hug,
    /// The end equals the parent's end.
    Fill,
    /// End = start + duration.
    Fixed(Fixed),
}

/// The fixed time size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fixed {
    /// The duration, ≥ 0.
    pub duration: Time,
}

impl<'de> Deserialize<'de> for Timing {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Timing, D::Error> {
        de::tagged(
            d,
            "mode",
            None,
            &["hug", "fill", "fixed"],
            |mode, rest| match mode {
                "hug" => no_fields(rest).map(|()| Timing::Hug),
                "fill" => no_fields(rest).map(|()| Timing::Fill),
                _ => from_value(rest).map(Timing::Fixed),
            },
        )
    }
}

/// How a container lays out its children in time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Arrange {
    /// One after another, in `order`.
    Sequence,
    /// Within the parent's span; the constraints place them.
    Parallel,
}

/// The transition into a scene from its previous sibling (`spec/02` §3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    /// The kind of bond.
    pub bond: Bond,
    /// The element that carries the bond, a descendant of this scene; absent iff `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<Id>,
    /// Overlap with the previous sibling, ≥ 0; `{"ms": 0}` is a hard cut.
    pub overlap: Time,
    /// Why this transition.
    pub cause: Description,
}

/// What ties two shots together (FELSEFE principle 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Bond {
    /// A persistent element.
    PersistentElement,
    /// A match cut.
    MatchCut,
    /// A camera move.
    CameraMove,
    /// No bond; allowed by the schema, caught by the linter (SRK-01).
    #[serde(rename = "none")]
    NoBond,
}

/// A time or time difference (`spec/01` §6.2): milliseconds or beats, never both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Time {
    /// Milliseconds, |n| ≤ 3 600 000.
    Ms(Ms),
    /// `beats/div` beats, in lowest terms.
    Beats(Beats),
}

/// Milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ms {
    /// Milliseconds.
    pub ms: i64,
}

/// A musical duration: `beats/div` beats.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Beats {
    /// Numerator, |n| ≤ 10 000.
    pub beats: i64,
    /// Denominator: 1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48 or 64.
    pub div: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BeatsFields {
    beats: i64,
    div: i64,
}

impl Time {
    /// `n` milliseconds.
    #[must_use]
    pub fn ms(n: i64) -> Time {
        Time::Ms(Ms { ms: n })
    }

    /// `beats/div` beats, as written.
    #[must_use]
    pub fn beats(beats: i64, div: i64) -> Time {
        Time::Beats(Beats { beats, div })
    }
}

impl<'de> Deserialize<'de> for Time {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Time, D::Error> {
        let value = crate::Value::deserialize(d)?;
        let read = || -> Result<Time, DeError> {
            if value.get("ms").is_some() {
                return from_value(&value).map(Time::Ms);
            }
            let BeatsFields { beats, div } = from_value(&value)?;
            if div >= 1 && !reduced(beats, div) {
                return Err(DeError::new(
                    Code::NotReduced,
                    format!("{beats}/{div} beats is not in lowest terms"),
                ));
            }
            Ok(Time::beats(beats, div))
        };
        read().map_err(DeError::reraise)
    }
}

/// `gcd(|n|, d) = 1` with `d ≥ 1`, and `d = 1` when `n = 0` (`spec/01` §5).
fn reduced(n: i64, d: i64) -> bool {
    d >= 1 && gcd(n.unsigned_abs(), d.unsigned_abs()) == 1
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// A self-describing value: one key, the key names the type (`spec/02` §4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum PropValue {
    /// User-visible text.
    Text(Text),
    /// A unitless count.
    Int(i64),
    /// A boolean.
    Bool(bool),
    /// A symbol the primitive declares.
    Enum(Id),
    /// A length or position in design pixels.
    Px(i64),
    /// A ratio in thousandths.
    Milli(i64),
    /// An angle in thousandths of a degree.
    Mdeg(i64),
    /// A duration or time difference.
    Time(Time),
    /// A token reference.
    Token(TokenId),
    /// An asset reference.
    Asset(Id),
    /// A node reference.
    Node(Id),
    /// An ordered list, at most 256 elements.
    List(Vec<PropValue>),
}

/// A motion intent (`spec/02` §5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Motion {
    /// Enter, exit or in place.
    pub role: Role,
    /// The motion's only curve source: a spring, bezier, `exp_in` or linear token.
    pub curve: TokenId,
    /// Forbidden for a spring (its duration is T); required otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<Time>,
    /// Why this motion.
    pub cause: Description,
    /// The primitive's parameters for this slot.
    pub props: BTreeMap<Id, PropValue>,
}

/// A motion's role.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Starts at the node's start.
    Enter,
    /// Ends at the node's end.
    Exit,
    /// In place.
    Standard,
}

/// A hand-pinned keyframe (`spec/02` §6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Keyframe {
    /// An animatable parameter of the primitive.
    pub property: Id,
    /// The instant: an anchor plus an offset.
    pub at: KeyframeAt,
    /// The value.
    pub value: KeyframeValue,
    /// The previous keyframe of the same property, if the value travels from it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Id>,
    /// The curve from `from`; required with `from`, forbidden without; never a spring.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve: Option<TokenId>,
}

/// A keyframe's instant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KeyframeAt {
    /// The anchor it rides on.
    pub anchor: Anchor,
    /// The offset from the anchor.
    pub offset: Time,
}

/// The values a keyframe may hold (`spec/02` §6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum KeyframeValue {
    /// Design pixels.
    Px(i64),
    /// Thousandths.
    Milli(i64),
    /// Thousandths of a degree.
    Mdeg(i64),
    /// A color token.
    Token(TokenId),
}

/// A token's value, copied into the document (`spec/02` §7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Token {
    /// A spring: Apple's perceptual model.
    Spring(Spring),
    /// A cubic bezier and its allowed duration range.
    Bezier(Bezier),
    /// Exponential acceleration; never slows down.
    ExpIn(ExpIn),
    /// Linear, by deliberate choice only.
    Linear(Linear),
    /// One color.
    Color(Color),
    /// An ordered set of colors.
    Palette(Palette),
    /// A type style.
    Type(TypeStyle),
}

impl<'de> Deserialize<'de> for Token {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Token, D::Error> {
        const KINDS: &[&str] = &[
            "spring", "bezier", "exp_in", "linear", "color", "palette", "type",
        ];
        de::tagged(d, "kind", None, KINDS, |kind, rest| match kind {
            "spring" => from_value(rest).map(Token::Spring),
            "bezier" => from_value(rest).map(Token::Bezier),
            "exp_in" => from_value(rest).map(Token::ExpIn),
            "linear" => from_value(rest).map(Token::Linear),
            "color" => from_value(rest).map(Token::Color),
            "palette" => from_value(rest).map(Token::Palette),
            _ => from_value(rest).map(Token::Type),
        })
    }
}

impl Token {
    /// Where the token was copied from.
    #[must_use]
    pub fn source(&self) -> &Source {
        match self {
            Token::Spring(t) => &t.source,
            Token::Bezier(t) => &t.source,
            Token::ExpIn(t) => &t.source,
            Token::Linear(t) => &t.source,
            Token::Color(t) => &t.source,
            Token::Palette(t) => &t.source,
            Token::Type(t) => &t.source,
        }
    }

    /// The allowed duration range of a non-spring motion token, in ms.
    #[must_use]
    pub fn duration_range(&self) -> Option<(i64, i64)> {
        match self {
            Token::Bezier(t) => Some((t.min_ms, t.max_ms)),
            Token::ExpIn(t) => Some((t.min_ms, t.max_ms)),
            Token::Linear(t) => Some((t.min_ms, t.max_ms)),
            _ => None,
        }
    }

    /// Whether a motion may use it as its curve.
    #[must_use]
    pub fn is_motion_curve(&self) -> bool {
        matches!(
            self,
            Token::Spring(_) | Token::Bezier(_) | Token::ExpIn(_) | Token::Linear(_)
        )
    }
}

/// A spring token: k = (2π/T)², c = (1 − b)·4π/T, m = 1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spring {
    /// T, 1–5000 ms.
    pub duration_ms: i64,
    /// b, 0–999 thousandths.
    pub bounce_milli: i64,
    /// Where it was copied from.
    pub source: Source,
}

/// A bezier token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Bezier {
    /// 0–1000.
    pub x1_milli: i64,
    /// −1000–2000.
    pub y1_milli: i64,
    /// 0–1000.
    pub x2_milli: i64,
    /// −1000–2000.
    pub y2_milli: i64,
    /// Shortest allowed duration; 1 ≤ min ≤ max.
    pub min_ms: i64,
    /// Longest allowed duration; ≤ 10 000.
    pub max_ms: i64,
    /// Where it was copied from.
    pub source: Source,
}

/// An exponential acceleration token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExpIn {
    /// τ, 1–5000 ms.
    pub tau_ms: i64,
    /// Shortest allowed duration.
    pub min_ms: i64,
    /// Longest allowed duration.
    pub max_ms: i64,
    /// Where it was copied from.
    pub source: Source,
}

/// A linear token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Linear {
    /// Shortest allowed duration.
    pub min_ms: i64,
    /// Longest allowed duration.
    pub max_ms: i64,
    /// Where it was copied from.
    pub source: Source,
}

/// A color token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Color {
    /// The color.
    pub srgb: Srgb,
    /// Where it was copied from.
    pub source: Source,
}

/// A palette token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    /// 1–16 colors, in order.
    pub srgb: Vec<Srgb>,
    /// Where it was copied from.
    pub source: Source,
}

/// A type style token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TypeStyle {
    /// A `font` asset.
    pub font: Id,
    /// 1–2000.
    pub size_px: i64,
    /// The `wght` axis value, 1–1000.
    pub weight: i64,
    /// Thousandths of an em, −200–200.
    pub tracking_milli_em: i64,
    /// Thousandths, 500–3000.
    pub line_height_milli: i64,
    /// Where it was copied from.
    pub source: Source,
}

/// An asset slot (`spec/02` §8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    /// What it is.
    pub kind: AssetKind,
    /// The content's BLAKE3 hash; absent while the asset is asked for but not provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<ContentHash>,
    /// What it is and where it came from.
    pub note: Description,
}

/// An asset kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    /// A font.
    Font,
    /// An image.
    Image,
    /// A video.
    Video,
    /// Audio.
    Audio,
    /// A vector drawing.
    Vector,
    /// A table of data in `atelier.table@1` (schema 2, `spec/02` §8.1).
    Table,
}

/// "Do not touch", for agents (`spec/02` §9, `spec/04` §5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Lock {
    /// The locked path or path prefix.
    pub path: Path,
    /// Why it is locked.
    pub cause: Description,
}

/// An explicit constraint (`spec/03` §3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Constraint {
    /// `to ≥ from + min_gap`.
    Order(OrderConstraint),
    /// `to = from + delta`.
    Offset(Offset),
    /// The anchor lands on the next grid point at or after it, plus `shift`.
    Snap(Snap),
    /// `anchor = at_ms`.
    Pin(Pin),
    /// `to = from + delta_px`, places `to` (schema 2, `spec/03` §10.4).
    Align(AlignConstraint),
    /// `to ≥ from + min_px` (schema 2, `spec/03` §10.4).
    Gap(GapConstraint),
}

impl<'de> Deserialize<'de> for Constraint {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Constraint, D::Error> {
        de::tagged(
            d,
            "kind",
            None,
            &["order", "offset", "snap", "pin", "align", "gap"],
            |kind, rest| match kind {
                "order" => from_value(rest).map(Constraint::Order),
                "offset" => from_value(rest).map(Constraint::Offset),
                "snap" => from_value(rest).map(Constraint::Snap),
                "pin" => from_value(rest).map(Constraint::Pin),
                "align" => from_value(rest).map(Constraint::Align),
                _ => from_value(rest).map(Constraint::Gap),
            },
        )
    }
}

/// `to ≥ from + min_gap`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OrderConstraint {
    /// The earlier anchor.
    pub from: Anchor,
    /// The later anchor.
    pub to: Anchor,
    /// The least gap; may be negative (an upper bound).
    pub min_gap: Time,
    /// Why.
    pub cause: Description,
}

/// `to = from + delta`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Offset {
    /// The reference anchor.
    pub from: Anchor,
    /// The placed anchor.
    pub to: Anchor,
    /// The fixed difference; negative is an overlap.
    pub delta: Time,
    /// Why.
    pub cause: Description,
}

/// Snap to the beat grid, forward only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Snap {
    /// The anchor that snaps.
    pub anchor: Anchor,
    /// Beats or bars.
    pub grid: Grid,
    /// Added to the grid point; negative cuts just before the beat.
    pub shift: Time,
    /// Why.
    pub cause: Description,
}

/// A snap grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Grid {
    /// Every beat.
    Beat,
    /// Every downbeat.
    Bar,
}

/// A hand-pinned instant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    /// The pinned anchor.
    pub anchor: Anchor,
    /// Milliseconds from the film's start, 0–3 600 000.
    pub at_ms: i64,
    /// Why.
    pub cause: Description,
}

/// Alignment and placement in space: `to = from + delta_px` (`spec/03` §10.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AlignConstraint {
    /// The reference: a canvas line or a position.
    pub from: SpaceAnchor,
    /// The placed position; its parameter no longer counts.
    pub to: SpaceAnchor,
    /// The fixed difference in design pixels, |n| ≤ 65 536.
    pub delta_px: i64,
    /// Why.
    pub cause: Description,
}

/// Room and bounds in space: `to ≥ from + min_px` (`spec/03` §10.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GapConstraint {
    /// The earlier position or line.
    pub from: SpaceAnchor,
    /// The later position or line.
    pub to: SpaceAnchor,
    /// The least difference in design pixels, |n| ≤ 65 536; negative is an upper bound.
    pub min_px: i64,
    /// Why.
    pub cause: Description,
}
