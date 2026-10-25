//! The primitive contract (`spec/02` §10, ADR 0028): the types a contract file is read into.
//!
//! Every field is required; only range bounds, `uses`, `repeat`, `content_change` and
//! `superseded_by` may be absent. An absent bound means the value type's own range (`spec/01`).

use std::collections::BTreeMap;

use atelier_doc::{AssetKind, ContentHash, Id, PrimitiveRef, Role, TextRole, Token};
use serde::Deserialize;

/// One primitive's contract.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    /// The immutable reference, e.g. `text@1`.
    pub id: PrimitiveRef,
    /// Whether the evaluation semantics are written or only the contract.
    pub stage: Stage,
    /// What it is.
    pub about: String,
    /// When to use it.
    pub when: String,
    /// When not to use it.
    pub not_when: String,
    /// Codes in `references/techniques.md`.
    pub techniques: Vec<String>,
    /// The `text_role` values a layer of this primitive may take.
    pub text_roles: Vec<TextRole>,
    /// The parameter schema (§10.1).
    pub props: BTreeMap<Id, Param>,
    /// Parameters open to hand-pinned keyframes (§10.3).
    pub animatable: Vec<Id>,
    /// Properties that move without a slot, all the time.
    pub ambient: BTreeMap<Id, Channel>,
    /// The motion slots (§10.2).
    pub slots: BTreeMap<Id, Slot>,
    /// The reading window (§10.4).
    pub reading: Reading,
    /// The implicit time constraints, R11 (§10.5), by name; the name is the source label's
    /// last part, `primitive:<node>:<rule>`.
    pub rules: BTreeMap<Id, TimeRule>,
    /// Determinism (§10.6).
    pub randomness: Randomness,
    /// What evaluates it: the engine's built-in evaluation of this data, or code.
    pub behavior: Behavior,
    /// A later primitive that took its place (ADR 0086). Documents bound to this one keep it
    /// and its meaning; new ones are written with the successor.
    #[serde(default)]
    pub superseded_by: Option<PrimitiveRef>,
}

/// What evaluates a primitive. Code-backed primitives are first-class: they declare the same
/// contract, so the solver, the linters and the quality gates treat them like data ones. The
/// runtime that runs the code is a separate track; this is only its slot.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Behavior {
    /// The engine evaluates the contract's slots itself.
    Data,
    /// Sandboxed code evaluates it.
    Code(Code),
}

/// The code of a code-backed primitive.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Code {
    /// At least one module; at most one logic module.
    pub modules: Vec<Module>,
}

/// One module of a code-backed primitive. Its bytes are pinned by hash: changing the code is a
/// new primitive version, as changing the contract is.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Module {
    /// What the module does.
    pub kind: ModuleKind,
    /// Its language; logic is TypeScript, a shader is WGSL.
    pub language: Language,
    /// The file, relative to the contract file.
    pub path: String,
    /// The BLAKE3 hash of the file's bytes (`spec/05` §2).
    pub hash: ContentHash,
    /// The entry point the runtime calls.
    pub entry: Id,
    /// TypeScript only: the JavaScript the TypeScript compiles to at authoring time, the bytes
    /// the runtime runs (ADR 0046). A shader has none.
    pub compiled: Option<Compiled>,
}

/// A logic module's compiled JavaScript, pinned like its source.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Compiled {
    /// The file, relative to the contract file.
    pub path: String,
    /// The BLAKE3 hash of the file's bytes (`spec/05` §2).
    pub hash: ContentHash,
}

/// The role of a module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleKind {
    /// Frame-pure logic: (parameters, slot progress, frame, seed) → property values. No I/O, no
    /// clock, randomness only from the contract's seed.
    Logic,
    /// A shader that draws the layer from the property values.
    Shader,
}

/// A module's language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    /// TypeScript, run in the sandboxed engine.
    Typescript,
    /// WGSL.
    Wgsl,
}

/// How far a primitive is defined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// The contract and the evaluation semantics.
    Defined,
    /// The contract only; the semantics come with its evaluation (A3.3).
    Draft,
}

/// A parameter's type and range, named like the document's self-describing value
/// (`spec/02` §4).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Param {
    /// `{"text": …}`.
    Text(Empty),
    /// `{"int": n}`.
    Int(Range),
    /// `{"bool": b}`.
    Bool(Empty),
    /// `{"enum": …}`, one of these symbols; a symbol may require parameters of its own.
    Enum(BTreeMap<Id, Variant>),
    /// `{"px": n}`.
    Px(Range),
    /// `{"milli": n}`.
    Milli(Range),
    /// `{"mdeg": n}`.
    Mdeg(Range),
    /// `{"time": …}`, bounded in milliseconds.
    Time(TimeRange),
    /// `{"token": …}` of one of these kinds.
    Token(Kinds<TokenKind>),
    /// `{"asset": …}` of one of these kinds.
    Asset(Kinds<AssetKind>),
    /// `{"node": …}`: a layer, of one of these primitives if `uses` is given.
    Node(NodeParam),
    /// `{"list": […]}`.
    List(Box<ListParam>),
}

impl Param {
    /// The document's name for the value this parameter takes.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Param::Text(_) => "text",
            Param::Int(_) => "int",
            Param::Bool(_) => "bool",
            Param::Enum(_) => "enum",
            Param::Px(_) => "px",
            Param::Milli(_) => "milli",
            Param::Mdeg(_) => "mdeg",
            Param::Time(_) => "time",
            Param::Token(_) => "token",
            Param::Asset(_) => "asset",
            Param::Node(_) => "node",
            Param::List(_) => "list",
        }
    }
}

/// No fields.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

/// Inclusive bounds on an integer.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    /// The least value.
    pub min: Option<i64>,
    /// The greatest value.
    pub max: Option<i64>,
}

/// Inclusive bounds on a time, in milliseconds; a beat time is measured with the tempo.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeRange {
    /// The least value.
    pub min_ms: Option<i64>,
    /// The greatest value.
    pub max_ms: Option<i64>,
}

/// The kinds a reference may point at.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kinds<K> {
    /// At least one.
    pub kinds: Vec<K>,
}

/// A token's `kind` (`spec/02` §7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenKind {
    /// `spring`.
    Spring,
    /// `bezier`.
    Bezier,
    /// `exp_in`.
    ExpIn,
    /// `linear`.
    Linear,
    /// `color`.
    Color,
    /// `palette`.
    Palette,
    /// `type`.
    Type,
}

impl TokenKind {
    /// The kind of a token.
    #[must_use]
    pub fn of(token: &Token) -> TokenKind {
        match token {
            Token::Spring(_) => TokenKind::Spring,
            Token::Bezier(_) => TokenKind::Bezier,
            Token::ExpIn(_) => TokenKind::ExpIn,
            Token::Linear(_) => TokenKind::Linear,
            Token::Color(_) => TokenKind::Color,
            Token::Palette(_) => TokenKind::Palette,
            Token::Type(_) => TokenKind::Type,
        }
    }
}

/// A layer reference.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeParam {
    /// The primitives the layer may use; absent, any.
    pub uses: Option<Vec<PrimitiveRef>>,
}

/// A list and its items.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListParam {
    /// Every item's type.
    pub items: Param,
    /// The least length.
    pub min_len: Option<i64>,
    /// The greatest length; the document allows 256.
    pub max_len: Option<i64>,
    /// Another list parameter this one must be as long as.
    pub same_len_as: Option<Id>,
}

/// One symbol of an enum parameter.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    /// Parameters this symbol requires beside the enum; forbidden with another symbol.
    pub props: BTreeMap<Id, Param>,
    /// Properties this symbol animates, in its slot.
    pub animates: BTreeMap<Id, Channel>,
}

/// What kind of change an animated property makes. The reduced-motion rule
/// (`cekirdek-mimari.md` §8.1) is built on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    /// Position in the plane.
    Translate,
    /// Position in z.
    Depth,
    /// Size.
    Scale,
    /// Rotation.
    Rotate,
    /// Opacity.
    Opacity,
    /// Blur.
    Blur,
    /// Color.
    Color,
    /// A mask's shape.
    Mask,
    /// The content itself changes, e.g. the word.
    Content,
}

/// A motion slot (§10.2).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    /// The roles a motion in this slot may take.
    pub roles: Vec<Role>,
    /// What the motion does: the evaluation semantics.
    pub does: String,
    /// The slot's parameter schema.
    pub props: BTreeMap<Id, Param>,
    /// Properties it animates whatever its parameters; enum symbols may add more.
    pub animates: BTreeMap<Id, Channel>,
    /// For a slot that recurs: how often, and which occurrence the anchors mark.
    pub repeat: Option<Repeat>,
    /// Where in the motion the content changes.
    pub content_change: Option<ContentChange>,
}

/// How often a slot recurs.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repeat {
    /// The count.
    pub times: Count,
    /// Which occurrence `<node>.<slot>.start` and `.end` mark.
    pub anchors: RepeatAnchors,
}

/// A count from a list parameter: its length minus a constant.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Count {
    /// The list parameter.
    pub len_of: Id,
    /// Subtracted from its length.
    pub minus: i64,
}

/// Which occurrence a recurring slot's anchors mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatAnchors {
    /// The first.
    First,
}

/// Where the content changes in a motion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentChange {
    /// On the single frame where the slot's curve is fastest (T71): the eye follows the
    /// motion, not the change.
    PeakSpeed,
}

/// The reading window (§10.4, `spec/03` §4); applies when `text_role` is `read`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reading {
    /// No text to read.
    None,
    /// One window between two anchors: R10, an edge of the solver.
    Span(Span),
    /// One fixed window per list item, checked by the contract (`reading_window`).
    Each(Each),
}

/// A window between anchors.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Span {
    /// The text parameter read.
    pub text: Id,
    /// Start candidates; the first the layer has is the window's start.
    pub from: Vec<Point>,
    /// End candidates; the first the layer has is the window's end.
    pub to: Vec<Point>,
}

/// A fixed window per item.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Each {
    /// The list parameter whose text items are read.
    pub list: Id,
    /// The time parameter that is each item's window.
    pub every: Id,
}

/// An anchor of the layer itself: `start`, `end`, `<slot>.start` or `<slot>.end`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct Point(String);

impl Point {
    /// As written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The slot it belongs to, if it is a slot's anchor.
    #[must_use]
    pub fn slot(&self) -> Option<&str> {
        self.0.split_once('.').map(|(slot, _)| slot)
    }

    /// Whether it is well formed: `start`, `end`, or a slot name and `.start` or `.end`.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        match self.0.split_once('.') {
            None => matches!(self.0.as_str(), "start" | "end"),
            Some((slot, edge)) => {
                atelier_doc::text::is_id(slot)
                    && !matches!(slot, "start" | "end")
                    && matches!(edge, "start" | "end")
            }
        }
    }

    /// The anchor on `node`, if the layer has it: a slot's anchors exist only when the layer
    /// has a motion in that slot.
    #[must_use]
    pub fn on(&self, node: &str, has_motion: impl Fn(&str) -> bool) -> Option<String> {
        match self.slot() {
            Some(slot) if !has_motion(slot) => None,
            _ => Some(format!("{node}.{}", self.0)),
        }
    }
}

/// A difference constraint between the layer's own anchors (R11, ADR 0018).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeRule {
    /// The anchor the bound starts from.
    pub from: Point,
    /// The bounded anchor.
    pub to: Point,
    /// `to ≥ from + bound` or `to = from + bound`.
    pub op: RuleOp,
    /// The bound, from the parameters.
    pub bound: Bound,
    /// How a conflict report may relax it (`spec/03` §7.5).
    pub relax: Relax,
}

/// The comparison of a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleOp {
    /// `to ≥ from + bound`.
    AtLeast,
    /// `to = from + bound`.
    Equal,
}

/// A bound: a time parameter, times a list parameter's length if given.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bound {
    /// The time parameter.
    pub param: Id,
    /// The list parameter whose length multiplies it.
    pub times_len: Option<Id>,
}

/// How a rule relaxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relax {
    /// By changing the bound's time parameter.
    Param,
    /// Structural; no remedy.
    None,
}

/// Where randomness comes from (§10.6).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Randomness {
    /// None: evaluation is a pure function of the parameters and the frame.
    None,
    /// Only from this integer parameter.
    Seed(Id),
}
