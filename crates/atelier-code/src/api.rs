//! The logic module's API (ADR 0046): what the evaluator gives the module at one frame and
//! what the module gives back. Both cross the sandbox boundary as JSON text through one serde
//! reading; the TypeScript types in `packages/types` are generated from these types (ADR 0016).
//!
//! The module is frame-pure: its output is a function of [`LogicInput`] alone.

use std::collections::BTreeMap;

use atelier_doc::{Canvas, Fps, Id, Role, Time, TokenId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What a logic module is given at one frame.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LogicInput {
    /// The frame, at the film's frame rate.
    pub frame: i64,
    /// The film's frame rate.
    pub fps: Fps,
    /// The layer's first frame.
    pub start: i64,
    /// The frame after the layer's last.
    pub end: i64,
    /// The design canvas.
    pub canvas: Canvas,
    /// The contract's seed parameter; absent when the contract has no randomness.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<i64>,
    /// The layer's parameters at this frame; a keyframed one carries its interpolated value.
    pub props: BTreeMap<Id, Prop>,
    /// The layer's motions at this frame, by slot.
    pub slots: BTreeMap<Id, SlotState>,
}

/// A parameter value, named like the document's self-describing value (`spec/02` §4).
/// Lengths, ratios and angles are numbers rather than integers: a keyframed value lies between
/// its keyframes.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Prop {
    /// User-visible text.
    Text(String),
    /// A unitless count.
    Int(i64),
    /// A boolean.
    Bool(bool),
    /// A symbol the primitive declares.
    Enum(Id),
    /// Design pixels.
    Px(f64),
    /// Thousandths.
    Milli(f64),
    /// Thousandths of a degree.
    Mdeg(f64),
    /// A duration, as the document writes it.
    Time(Time),
    /// A token's id.
    Token(TokenId),
    /// An asset's id.
    Asset(Id),
    /// A node's id.
    Node(Id),
    /// An ordered list.
    List(Vec<Prop>),
}

/// One motion at this frame.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SlotState {
    /// Its role.
    pub role: Role,
    /// The curve's progress: 0 before the motion, 1 after it; a spring may overshoot.
    pub progress: f64,
    /// The motion's first frame.
    pub start: i64,
    /// The frame its curve reaches its end.
    pub end: i64,
    /// The motion's own parameters.
    pub props: BTreeMap<Id, Prop>,
}

/// What a logic module returns: a value for some of the properties its contract declares
/// (the slots' `animates` and `ambient`), each of the type its channel takes. A property it
/// leaves out does not move.
pub type LogicOutput = BTreeMap<Id, ChannelValue>;

/// A property's value; its channel decides which form is right.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum ChannelValue {
    /// `opacity` (0–1, multiplied) or `scale` (≥ 0, multiplied).
    Number(f64),
    /// `translate`: design pixels, added.
    Pair([f64; 2]),
    /// `content`: the layer's vector content.
    Drawing(Drawing),
}

/// Vector content the engine draws in its own vector node: filled paths in the layer's
/// coordinates, one ink.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    /// The name of the layer's color-token parameter that fills the paths.
    pub ink: Id,
    /// The paths; their coverage is united.
    pub paths: Vec<Path>,
}

/// One filled path.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Path {
    /// How its inside is decided.
    pub rule: FillRule,
    /// Its segments; a contour starts with `move`.
    pub segs: Vec<Seg>,
}

/// A fill rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FillRule {
    /// Non-zero winding.
    NonZero,
    /// Even-odd.
    EvenOdd,
}

/// A path segment, in design pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Seg {
    /// Starts a contour.
    Move([f64; 2]),
    /// A straight line.
    Line([f64; 2]),
    /// A quadratic curve: control point, end.
    Quad([[f64; 2]; 2]),
    /// A cubic curve: two control points, end.
    Cubic([[f64; 2]; 3]),
    /// Closes the contour.
    Close,
}

/// A layer as its logic module places it, after the channels are applied.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    /// The product of the `opacity` values, 0–1.
    pub opacity: f64,
    /// The sum of the `translate` values.
    pub translate: [f64; 2],
    /// The product of the `scale` values.
    pub scale: f64,
    /// The `content` value, if any.
    pub drawing: Option<Drawing>,
}
