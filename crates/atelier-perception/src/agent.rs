//! Agent output schemas (A4.1): the structured outputs the brain's agents write and read,
//! typed here and generated to `packages/types/src/agent.ts` (ADR 0016, 0065).
//!
//! The centre is the motion spec, one language for three roles (`docs/mimari.md` §3.5,
//! `docs/cozumler.md` Y1.3): the director fills it as a *plan* (the target), the analyzer
//! fills it as a *measurement* (from telemetry, without rendering) and the critic fills it as
//! a *critique*. [`diff`] compares a plan with a measurement and returns critiques; the compile
//! loop hands them back to the writer as its test report (ADR 0051 §5). Beside it: the
//! director's routes with their typicality estimates (ADR 0054 §1), claims (ADR 0051 §6),
//! the judge's verdict and what the judge is allowed to see (ADR 0053), and the calibration
//! pair of the judge's first experiment.
//!
//! Numbers are integers in named units, as in the document (`spec/01` §2); times are exact
//! milliseconds ([`Rational`]), as in the conflict report. Text fields obey the document's
//! grammars ([`Description`], [`Id`], [`Source`]). No field has a default: a missing field is
//! a parse error, as everywhere in the document model.

use std::cmp::Ordering;
use std::fmt;

use atelier_doc::{ContentHash, Description, Fix, Id, Rational, Source};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Which role filled a [`MotionSpec`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SpecKind {
    /// The director's target for the shot, written before the script.
    Plan,
    /// What the analyzer read from telemetry; never carries a cause.
    Measurement,
    /// The critic's reading: critiques with time, element, measure and suggestion.
    Critique,
}

/// The motion spec: one shot's motion as plan, measurement or critique, in one schema
/// (`docs/mimari.md` §3.5). A plan lists the events and relations the director wants; a
/// measurement lists the events and relations the analyzer found; a critique lists critiques.
/// Each kind may fill every part: a measurement can carry the linter's critiques, a plan can
/// carry the director's own warnings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MotionSpec {
    /// Who filled it: plan, measurement or critique.
    pub kind: SpecKind,
    /// The shot.
    pub shot: Id,
    /// Who wrote it, in the actor grammar: `director@3`, `critic@1`, `atelier-perception@0`
    /// (`spec/04` §1). The judge never sees this field (ADR 0053 §2): [`JudgeView`].
    pub by: Source,
    /// Motions of one property of one element, in start order.
    pub events: Vec<MotionEvent>,
    /// Timing relations between event edges: "the title enters 120 ms after the card".
    pub relations: Vec<Relation>,
    /// Critiques: time, element, measure, suggestion (FELSEFE, principle 10).
    pub critiques: Vec<Critique>,
}

/// One motion: one property of one element over a window.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MotionEvent {
    /// The layer.
    pub element: Id,
    /// The property, by the document's name: `x`, `y`, `scale`, `opacity`…
    pub property: Id,
    /// When it starts, film milliseconds.
    pub start_ms: Rational,
    /// When it ends.
    pub end_ms: Rational,
    /// The value at the start, in `unit`.
    pub from: i64,
    /// The value at the end, in `unit`.
    pub to: i64,
    /// The unit of `from` and `to`.
    pub unit: Unit,
    /// The curve: the token's numbers in a plan, the classification in a measurement.
    pub curve: CurveClass,
    /// When the speed peaks, if the curve has a peak inside the window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peak_ms: Option<Rational>,
    /// The motion's `because`; a plan carries it, a measurement does not (`HRK-20`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<Description>,
}

/// The unit of a property value (`spec/02` §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    /// Design pixels.
    Px,
    /// Thousandths: scale, opacity, grain…
    Permille,
    /// Thousandths of a degree.
    Mdeg,
}

/// A curve family with its numbers; the analyzer's classification of a measured motion
/// (`docs/cozumler.md` Y1.2) or a plan's token (`spec/02` §7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CurveClass {
    /// Apple's perceptual spring: T and bounce.
    Spring {
        /// T, milliseconds.
        duration_ms: i64,
        /// b, thousandths.
        bounce_milli: i64,
    },
    /// A cubic bezier from (0, 0) to (1, 1), control points in thousandths.
    Bezier {
        /// First control point x.
        x1_milli: i64,
        /// First control point y.
        y1_milli: i64,
        /// Second control point x.
        x2_milli: i64,
        /// Second control point y.
        y2_milli: i64,
    },
    /// Exponential acceleration; never slows down.
    ExpIn {
        /// τ, milliseconds.
        tau_ms: i64,
    },
    /// Constant speed; by deliberate choice only (`HRK-06`).
    Linear,
    /// Measured, but no family fits: a hand-pinned keyframe path or a code-backed value.
    Unclassified,
}

/// One edge of an event, for relations and claims.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EventEdge {
    /// The layer.
    pub element: Id,
    /// The property; absent means the element's first start or last end over all its events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property: Option<Id>,
    /// Which edge.
    pub edge: Edge,
}

/// Which moment of an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Edge {
    /// The start of the window.
    Start,
    /// The end of the window.
    End,
    /// The speed peak; needs a `property` and an event with `peak_ms`.
    Peak,
}

/// How a relation binds its offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Bound {
    /// `a − b = offset`: a measurement, or a plan that wants exactly this.
    Exactly,
    /// `a − b ≥ offset`.
    AtLeast,
    /// `a − b ≤ offset`.
    AtMost,
}

/// A timing relation: `a` happens `offset_ms` after `b`, bound as `bound` says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Relation {
    /// The later edge.
    pub a: EventEdge,
    /// The earlier edge.
    pub b: EventEdge,
    /// How the offset binds.
    pub bound: Bound,
    /// `a − b`, milliseconds; negative when `a` comes first.
    pub offset_ms: Rational,
}

/// How serious a critique is (`docs/arastirma/01-…` §8, "Nasıl okunmalı").
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Reported only.
    Info,
    /// Goes to the critic and the report; does not block.
    Warning,
    /// The output is not shown to the user (FELSEFE, zero-tolerance list).
    Error,
}

/// The evidence behind a rule's threshold (FELSEFE, principle 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Evidence {
    /// The number comes from a standard or an official guideline.
    Standard,
    /// The number is ours; the source supports the direction. Calibrated with a human panel.
    Recommendation,
    /// No source; FELSEFE's taste, or an internal consistency rule.
    HouseRule,
}

/// A rule code: one of the research report's codes (`HRK-01`…) or a code of the engine
/// (`library_token`, `spec_diff`).
pub type RuleCode = String;

/// A measured quantity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    /// What was measured: `offset`, `simultaneous_starts`, `bounce`, `hold`…
    pub what: Id,
    /// The value, exact.
    pub value: Rational,
    /// Its unit.
    pub unit: MeasureUnit,
}

/// The unit of a [`Measure`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MeasureUnit {
    /// Milliseconds.
    Ms,
    /// Design pixels.
    Px,
    /// Thousandths.
    Permille,
    /// Thousandths of a degree.
    Mdeg,
    /// A count.
    Count,
}

/// What to do about a critique.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Suggestion {
    /// The suggestion, for people and agents.
    pub text: Description,
    /// The same as a single document change, when the critic can name the path (ADR 0027).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<Fix>,
}

/// One critique: time, element, measure, suggestion (FELSEFE, principle 10). "0:12.4'te
/// başlık ile kart aynı karede giriyor; kartı 120 ms geciktir."
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Critique {
    /// The rule.
    #[schemars(regex(pattern = r"^([A-Z]{3}-[0-9]{2}|[a-z][a-z0-9_]{0,63})$"))]
    pub rule: RuleCode,
    /// How serious.
    pub level: Level,
    /// The rule's evidence.
    pub evidence: Evidence,
    /// When it starts, film milliseconds.
    pub start_ms: Rational,
    /// When it ends.
    pub end_ms: Rational,
    /// Which layers.
    pub elements: Vec<Id>,
    /// What was measured.
    pub measured: Measure,
    /// What the plan or the rule expected, when there is a number to expect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<Measure>,
    /// What to do.
    pub suggestion: Suggestion,
}

/// The director's typicality estimate for a route (ADR 0054 §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Typicality {
    /// An unlikely route that still fits the brief; at least one per set.
    Low,
    /// Neither the obvious nor the surprising route.
    Mid,
    /// The route the model would reach for first.
    High,
}

/// One creative route.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Route {
    /// Its id, unique in the set.
    pub id: Id,
    /// The premise in one line.
    pub premise: Description,
    /// The visual metaphor or the narrative angle.
    pub metaphor: Description,
    /// "The user does X, the product changes Y, Z happens" (FELSEFE, principle 11).
    pub narrative_contract: Description,
    /// The director's own estimate.
    pub typicality: Typicality,
    /// Why this route fits the brief.
    pub why: Description,
}

/// The director's routes for one brief (ADR 0054 §1): three, at least one `low`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Routes {
    /// The brief's content hash, so the routes are tied to the words they answer.
    pub brief: ContentHash,
    /// The routes.
    pub routes: Vec<Route>,
}

/// How many routes a set has (ADR 0054 §1).
pub const ROUTE_COUNT: usize = 3;

/// Why a route set is not acceptable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteError {
    /// Not [`ROUTE_COUNT`] routes.
    Count(usize),
    /// No route estimated `low`.
    NoLowTypicality,
    /// Two routes share an id.
    DuplicateId(Id),
}

impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RouteError::Count(n) => write!(f, "{n} routes; the set has exactly {ROUTE_COUNT}"),
            RouteError::NoLowTypicality => f.write_str("no route is estimated `low`"),
            RouteError::DuplicateId(id) => write!(f, "two routes are `{}`", id.as_str()),
        }
    }
}

impl std::error::Error for RouteError {}

impl Routes {
    /// The gate of ADR 0054 §1: exactly three routes, unique ids, at least one `low`.
    ///
    /// # Errors
    ///
    /// The first rule broken, in the order above.
    pub fn check(&self) -> Result<(), RouteError> {
        if self.routes.len() != ROUTE_COUNT {
            return Err(RouteError::Count(self.routes.len()));
        }
        for (i, route) in self.routes.iter().enumerate() {
            if self.routes[..i].iter().any(|r| r.id == route.id) {
                return Err(RouteError::DuplicateId(route.id.clone()));
            }
        }
        if !self.routes.iter().any(|r| r.typicality == Typicality::Low) {
            return Err(RouteError::NoLowTypicality);
        }
        Ok(())
    }
}

/// Where a claim comes from (ADR 0051 §6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClaimOrigin {
    /// Written with the script; runs on that compile.
    Script,
    /// Born from a user's correction; kept as a project rule and run on every compile.
    Correction,
}

/// A claim: a relation the film must keep, with its reason. The editor writes one beside
/// every patch (`docs/cozumler.md` Y9.5); the same correction is never asked twice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    /// Its id.
    pub id: Id,
    /// The shot it reads.
    pub shot: Id,
    /// What must hold.
    pub relation: Relation,
    /// Why.
    pub because: Description,
    /// Where it comes from.
    pub origin: ClaimOrigin,
}

/// What a claim found in a measurement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClaimResult {
    /// The relation holds.
    Holds,
    /// It does not; this is the measured offset.
    Fails {
        /// `a − b` as measured.
        measured_ms: Rational,
    },
    /// An edge of the relation is not in the measurement.
    Unmeasured,
}

impl Claim {
    /// Reads the claim against a measurement of its shot.
    #[must_use]
    pub fn check(&self, measured: &MotionSpec) -> ClaimResult {
        match offset(measured, &self.relation) {
            None => ClaimResult::Unmeasured,
            Some(actual) if holds(&self.relation, actual) => ClaimResult::Holds,
            Some(actual) => ClaimResult::Fails {
                measured_ms: actual,
            },
        }
    }
}

/// The rule code of a critique [`diff`] writes.
pub const SPEC_DIFF: &str = "spec_diff";

/// Compares a plan with a measurement of the same shot: every planned relation that the
/// measurement breaks or lacks, and every planned event that the measurement lacks or moves,
/// as critiques (`docs/mimari.md` §3.5, "şartname farkı"). The order is the plan's; a plan
/// met in full gives an empty list. Only plans are compared: a measurement against a
/// measurement, or two plans, gives nothing.
#[must_use]
pub fn diff(plan: &MotionSpec, measured: &MotionSpec) -> Vec<Critique> {
    if plan.kind != SpecKind::Plan || measured.kind != SpecKind::Measurement {
        return Vec::new();
    }
    let mut out = Vec::new();
    for relation in &plan.relations {
        match edge_times(measured, relation) {
            Some((a, b)) if holds(relation, sub(a, b)) => {}
            Some((a, b)) => out.push(relation_critique(
                relation,
                sub(a, b),
                (min(a, b), max(a, b)),
                format!(
                    "{} is {} ms after {}; the plan wants {} {} ms",
                    edge_name(&relation.a),
                    ms(sub(a, b)),
                    edge_name(&relation.b),
                    bound_word(relation.bound),
                    ms(relation.offset_ms)
                ),
            )),
            None => {
                let zero = Rational { num: 0, den: 1 };
                out.push(relation_critique(
                    relation,
                    zero,
                    (zero, zero),
                    format!(
                        "{} or {} has no measured event; the plan relates them",
                        edge_name(&relation.a),
                        edge_name(&relation.b)
                    ),
                ));
            }
        }
    }
    for event in &plan.events {
        let found = measured
            .events
            .iter()
            .find(|e| e.element == event.element && e.property == event.property);
        match found {
            None => out.push(event_critique(
                event,
                "present",
                Rational { num: 0, den: 1 },
                MeasureUnit::Count,
                format!(
                    "{}.{} has no measured motion; the plan moves it",
                    event.element.as_str(),
                    event.property.as_str()
                ),
            )),
            Some(actual) if actual.start_ms != event.start_ms || actual.end_ms != event.end_ms => {
                out.push(event_critique(
                    event,
                    "start",
                    actual.start_ms,
                    MeasureUnit::Ms,
                    format!(
                        "{}.{} runs {}–{} ms; the plan wants {}–{} ms",
                        event.element.as_str(),
                        event.property.as_str(),
                        ms(actual.start_ms),
                        ms(actual.end_ms),
                        ms(event.start_ms),
                        ms(event.end_ms)
                    ),
                ));
            }
            Some(actual) if actual.curve != event.curve => out.push(event_critique(
                event,
                "curve",
                Rational { num: 0, den: 1 },
                MeasureUnit::Count,
                format!(
                    "{}.{} runs on {:?}; the plan wants {:?}",
                    event.element.as_str(),
                    event.property.as_str(),
                    actual.curve,
                    event.curve
                ),
            )),
            Some(_) => {}
        }
    }
    out
}

/// The judge's side of a pairwise comparison (ADR 0053).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// The pair's `a` shown first.
    Ab,
    /// The pair's `b` shown first.
    Ba,
}

/// Which clip a judge prefers; `a` and `b` are the pair's, whatever the order shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Preference {
    /// The pair's `a`.
    A,
    /// The pair's `b`.
    B,
    /// Neither.
    Tie,
}

/// A rubric dimension (`docs/mimari.md` §3.5, ADR 0053 §4).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Dimension {
    /// One focus, space, framing.
    Composition,
    /// Hierarchy, reading time, kinetic type.
    Typography,
    /// Timing, physics, choreography.
    Motion,
    /// Fit with the brand's identity.
    Brand,
    /// The narrative contract, cut by cut.
    Story,
    /// Signs of slop, by the research's list.
    Slop,
    /// How much of the film shows the product, the interface or an owned motif (`MRK-01`).
    BrandPresence,
    /// How many visible traces of generic defaults.
    VisibleTraces,
}

/// A frame of a reference the rubric anchors a dimension to: "motion 5/5 = 0001 at 6.0 s".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnchorFrame {
    /// The reference's id in `references/catalog.json`.
    #[schemars(regex(pattern = r"^[0-9]{4}$"))]
    pub reference: String,
    /// The frame's time in the reference, milliseconds.
    pub at_ms: i64,
}

/// The judge's reading of one dimension.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DimensionVerdict {
    /// The dimension.
    pub dimension: Dimension,
    /// Which clip is better on it.
    pub preferred: Preference,
    /// The anchor the judge compared against, when the rubric has one for this dimension.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<AnchorFrame>,
    /// Why, as a critique: time, element, measure, suggestion. A verdict without one does
    /// not count (ADR 0053 §4).
    pub because: Critique,
}

/// One judge's verdict on one pair in one order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Verdict {
    /// The pair.
    pub pair: Id,
    /// The order the clips were shown in.
    pub order: Order,
    /// The overall preference.
    pub preferred: Preference,
    /// Per dimension.
    pub dimensions: Vec<DimensionVerdict>,
    /// The judge, in the actor grammar: `judge@1`.
    pub by: Source,
    /// The model that judged, so the cross-family rule can be checked: `claude-opus-5-5`.
    pub model: Source,
}

/// Where a calibration pair comes from (ADR 0053, first experiment).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PairOrigin {
    /// Two references of the library, the same kind of moment, different tiers.
    Library,
    /// Two of our own early outputs.
    Own,
}

/// The kind of moment both clips of a pair show.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Moment {
    /// The film's opening.
    Opening,
    /// The logo lock-up.
    LogoLockup,
    /// A demonstration of the interface.
    UiDemo,
    /// A transition between shots.
    Transition,
    /// The closing.
    Closing,
}

/// A reference's quality tier (`references/README.md`).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    /// Exemplar.
    A,
    /// Strong, selectively.
    B,
    /// Anti-example: the slop museum.
    C,
}

/// Where a clip's frames come from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClipSource {
    /// A reference of the library.
    Reference {
        /// Its id in `references/catalog.json`.
        #[schemars(regex(pattern = r"^[0-9]{4}$"))]
        reference: String,
        /// Its tier, copied so a pair can be read without the catalog.
        tier: Tier,
    },
    /// Our own output.
    Own {
        /// The document's state hash.
        document: ContentHash,
        /// The render's hash report (ADR 0050).
        render: ContentHash,
    },
}

/// A clip: a window of a source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    /// Where the frames come from.
    pub source: ClipSource,
    /// The window's start in the source, milliseconds.
    pub start_ms: i64,
    /// The window's end.
    pub end_ms: i64,
}

/// Whether a pair can be judged yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PairStatus {
    /// The moment's windows or the brief are not written yet.
    Pending,
    /// Both clips and the brief are set; the pair can be shown.
    Ready,
}

/// One pair of the calibration set (ADR 0053, first experiment): 50 pairs, 20 from the
/// library and 30 of our own, each judged in both orders by two judge setups and ranked by
/// a human panel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CalibrationPair {
    /// Its id.
    pub id: Id,
    /// Where it comes from.
    pub origin: PairOrigin,
    /// The kind of moment both clips show.
    pub moment: Moment,
    /// What both clips try to do; what the judge reads beside the frames.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brief: Option<Description>,
    /// The first clip.
    pub a: Clip,
    /// The second clip.
    pub b: Clip,
    /// The human panel's preference, once ranked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub human: Option<Preference>,
    /// Whether it can be shown.
    pub status: PairStatus,
}

/// What a judge sees of one clip (ADR 0053 §2): the render, the telemetry, nothing of the
/// author. The type has no field for a script, a prompt or a rationale, so blinding is a
/// matter of construction, not of care.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClipView {
    /// The contact sheet's content hash.
    pub contact_sheet: ContentHash,
    /// The clip's content hash.
    pub clip: ContentHash,
    /// The measured motion spec of the clip; never a plan or a critique.
    pub telemetry: MotionSpec,
}

/// What a judge sees of a pair: the brief and two clips in the order asked, called first
/// and second so the view says nothing about which is the pair's `a` (ADR 0053 §1–§2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct JudgeView {
    /// The pair.
    pub pair: Id,
    /// The order shown.
    pub order: Order,
    /// What both clips try to do.
    pub brief: Description,
    /// Shown first.
    pub first: ClipView,
    /// Shown second.
    pub second: ClipView,
}

/// Any agent output, self-describing: what the brain's structured output channel carries
/// and the root of the generated schema (ADR 0065). Each variant is one of the types above.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AgentOutput {
    /// A plan, a measurement or a critique.
    MotionSpec(MotionSpec),
    /// The director's routes.
    Routes(Routes),
    /// A claim.
    Claim(Claim),
    /// A judge's verdict.
    Verdict(Verdict),
    /// What a judge is shown.
    JudgeView(JudgeView),
    /// A pair of the calibration set.
    CalibrationPair(CalibrationPair),
}

// --- helpers ---

/// The time of an edge in a spec, if the spec has it.
fn edge_ms(spec: &MotionSpec, edge: &EventEdge) -> Option<Rational> {
    let mut events = spec
        .events
        .iter()
        .filter(|e| e.element == edge.element)
        .filter(|e| edge.property.as_ref().is_none_or(|p| *p == e.property));
    match edge.edge {
        Edge::Start => events.map(|e| e.start_ms).min_by(cmp),
        Edge::End => events.map(|e| e.end_ms).max_by(cmp),
        Edge::Peak => {
            edge.property.as_ref()?;
            events.next()?.peak_ms
        }
    }
}

/// The measured times of a relation's edges, if both are measured.
fn edge_times(spec: &MotionSpec, relation: &Relation) -> Option<(Rational, Rational)> {
    Some((edge_ms(spec, &relation.a)?, edge_ms(spec, &relation.b)?))
}

/// `a − b` as measured, if both edges are measured.
fn offset(spec: &MotionSpec, relation: &Relation) -> Option<Rational> {
    edge_times(spec, relation).map(|(a, b)| sub(a, b))
}

fn min(a: Rational, b: Rational) -> Rational {
    if cmp(&a, &b) == Ordering::Greater {
        b
    } else {
        a
    }
}

fn max(a: Rational, b: Rational) -> Rational {
    if cmp(&a, &b) == Ordering::Less { b } else { a }
}

fn holds(relation: &Relation, actual: Rational) -> bool {
    match (relation.bound, cmp(&actual, &relation.offset_ms)) {
        (Bound::Exactly, Ordering::Equal)
        | (Bound::AtLeast, Ordering::Equal | Ordering::Greater)
        | (Bound::AtMost, Ordering::Equal | Ordering::Less) => true,
        (Bound::Exactly | Bound::AtLeast | Bound::AtMost, _) => false,
    }
}

fn relation_critique(
    relation: &Relation,
    actual: Rational,
    window: (Rational, Rational),
    text: String,
) -> Critique {
    Critique {
        rule: SPEC_DIFF.to_owned(),
        level: Level::Warning,
        evidence: Evidence::HouseRule,
        start_ms: window.0,
        end_ms: window.1,
        elements: vec![relation.a.element.clone(), relation.b.element.clone()],
        measured: Measure {
            what: id("offset"),
            value: actual,
            unit: MeasureUnit::Ms,
        },
        expected: Some(Measure {
            what: id("offset"),
            value: relation.offset_ms,
            unit: MeasureUnit::Ms,
        }),
        suggestion: Suggestion {
            text: description(text),
            fix: None,
        },
    }
}

fn event_critique(
    event: &MotionEvent,
    what: &str,
    value: Rational,
    unit: MeasureUnit,
    text: String,
) -> Critique {
    Critique {
        rule: SPEC_DIFF.to_owned(),
        level: Level::Warning,
        evidence: Evidence::HouseRule,
        start_ms: event.start_ms,
        end_ms: event.end_ms,
        elements: vec![event.element.clone()],
        measured: Measure {
            what: id(what),
            value,
            unit,
        },
        expected: None,
        suggestion: Suggestion {
            text: description(text),
            fix: None,
        },
    }
}

fn edge_name(edge: &EventEdge) -> String {
    let what = match edge.edge {
        Edge::Start => "start",
        Edge::End => "end",
        Edge::Peak => "peak",
    };
    match &edge.property {
        Some(p) => format!("{}.{}.{what}", edge.element.as_str(), p.as_str()),
        None => format!("{}.{what}", edge.element.as_str()),
    }
}

fn bound_word(bound: Bound) -> &'static str {
    match bound {
        Bound::Exactly => "exactly",
        Bound::AtLeast => "at least",
        Bound::AtMost => "at most",
    }
}

/// A rational as text: `120`, `3333.33`, `-50`.
fn ms(r: Rational) -> String {
    if r.den == 1 {
        return r.num.to_string();
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "film times are far below 2^53; the text is for people"
    )]
    let value = r.num as f64 / r.den as f64;
    format!("{value:.2}")
}

/// The ids and descriptions this module writes are fixed words and formatted numbers; they
/// obey the grammars by construction, and a test keeps it so.
fn id(s: &str) -> Id {
    Id::new(s).unwrap_or_else(|e| panic!("`{s}`: {e}"))
}

fn description(s: String) -> Description {
    let mut s = s;
    s.truncate(500);
    Description::new(s.clone()).unwrap_or_else(|e| panic!("`{s}`: {e}"))
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

/// `a − b` in lowest terms, `den ≥ 1`.
fn sub(a: Rational, b: Rational) -> Rational {
    let num = i128::from(a.num) * i128::from(b.den) - i128::from(b.num) * i128::from(a.den);
    let den = i128::from(a.den) * i128::from(b.den);
    let g = gcd(num, den).max(1);
    let (num, den) = (num / g, den / g);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "film times are below 3 600 000 ms with denominators below 1000; the \
                  lowest-terms difference fits i64"
    )]
    Rational {
        num: num as i64,
        den: den as i64,
    }
}

fn cmp(a: &Rational, b: &Rational) -> Ordering {
    (i128::from(a.num) * i128::from(b.den)).cmp(&(i128::from(b.num) * i128::from(a.den)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(num: i64, den: i64) -> Rational {
        Rational { num, den }
    }

    fn event(element: &str, property: &str, start: i64, end: i64) -> MotionEvent {
        MotionEvent {
            element: id(element),
            property: id(property),
            start_ms: r(start, 1),
            end_ms: r(end, 1),
            from: 0,
            to: 1000,
            unit: Unit::Permille,
            curve: CurveClass::Spring {
                duration_ms: 500,
                bounce_milli: 0,
            },
            peak_ms: None,
            cause: None,
        }
    }

    fn edge(element: &str, edge: Edge) -> EventEdge {
        EventEdge {
            element: id(element),
            property: None,
            edge,
        }
    }

    fn spec(kind: SpecKind, events: Vec<MotionEvent>, relations: Vec<Relation>) -> MotionSpec {
        MotionSpec {
            kind,
            shot: id("s1"),
            by: Source::new("director@1").expect("grammar"),
            events,
            relations,
            critiques: Vec::new(),
        }
    }

    fn after(a: &str, b: &str, bound: Bound, offset: i64) -> Relation {
        Relation {
            a: edge(a, Edge::Start),
            b: edge(b, Edge::Start),
            bound,
            offset_ms: r(offset, 1),
        }
    }

    #[test]
    fn a_plan_met_in_full_has_no_diff() {
        let plan = spec(
            SpecKind::Plan,
            vec![event("card", "opacity", 380, 880)],
            vec![after("card", "title", Bound::AtLeast, 120)],
        );
        let measured = spec(
            SpecKind::Measurement,
            vec![
                event("title", "opacity", 0, 500),
                event("card", "opacity", 380, 880),
            ],
            Vec::new(),
        );
        assert_eq!(diff(&plan, &measured), Vec::new());
    }

    #[test]
    fn a_broken_relation_is_a_critique_with_time_elements_measure_and_suggestion() {
        let plan = spec(
            SpecKind::Plan,
            Vec::new(),
            vec![after("card", "title", Bound::AtLeast, 120)],
        );
        let measured = spec(
            SpecKind::Measurement,
            vec![
                event("title", "opacity", 0, 500),
                event("card", "opacity", 0, 500),
            ],
            Vec::new(),
        );
        let out = diff(&plan, &measured);
        assert_eq!(out.len(), 1);
        let c = &out[0];
        assert_eq!(c.rule, SPEC_DIFF);
        assert_eq!(c.level, Level::Warning);
        assert_eq!(c.elements, vec![id("card"), id("title")]);
        assert_eq!(c.measured.value, r(0, 1));
        assert_eq!(c.expected.as_ref().map(|m| m.value), Some(r(120, 1)));
        assert_eq!(
            c.suggestion.text.as_str(),
            "card.start is 0 ms after title.start; the plan wants at least 120 ms"
        );
    }

    #[test]
    fn a_missing_or_moved_event_is_a_critique() {
        let plan = spec(
            SpecKind::Plan,
            vec![
                event("card", "opacity", 380, 880),
                event("title", "x", 0, 500),
            ],
            Vec::new(),
        );
        let measured = spec(
            SpecKind::Measurement,
            vec![event("card", "opacity", 400, 900)],
            Vec::new(),
        );
        let out = diff(&plan, &measured);
        let texts: Vec<&str> = out.iter().map(|c| c.suggestion.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "card.opacity runs 400–900 ms; the plan wants 380–880 ms",
                "title.x has no measured motion; the plan moves it",
            ]
        );
    }

    #[test]
    fn only_a_plan_against_a_measurement_is_compared() {
        let plan = spec(
            SpecKind::Plan,
            vec![event("card", "opacity", 0, 1)],
            Vec::new(),
        );
        let other = spec(SpecKind::Plan, Vec::new(), Vec::new());
        assert_eq!(diff(&plan, &other), Vec::new());
        assert_eq!(diff(&other, &plan), Vec::new());
    }

    #[test]
    fn claims_hold_fail_or_are_unmeasured() {
        let measured = spec(
            SpecKind::Measurement,
            vec![
                event("title", "opacity", 0, 500),
                event("card", "opacity", 380, 880),
            ],
            Vec::new(),
        );
        let claim = |relation: Relation| Claim {
            id: id("c"),
            shot: id("s1"),
            relation,
            because: Description::new("the title is read first").expect("grammar"),
            origin: ClaimOrigin::Correction,
        };
        assert_eq!(
            claim(after("card", "title", Bound::Exactly, 380)).check(&measured),
            ClaimResult::Holds
        );
        assert_eq!(
            claim(after("card", "title", Bound::AtMost, 300)).check(&measured),
            ClaimResult::Fails {
                measured_ms: r(380, 1)
            }
        );
        assert_eq!(
            claim(after("card", "hero", Bound::AtLeast, 0)).check(&measured),
            ClaimResult::Unmeasured
        );
    }

    #[test]
    fn edges_read_the_first_start_the_last_end_and_the_peak_of_a_property() {
        let mut peaked = event("card", "x", 100, 600);
        peaked.peak_ms = Some(r(350, 1));
        let measured = spec(
            SpecKind::Measurement,
            vec![event("card", "opacity", 380, 880), peaked],
            Vec::new(),
        );
        assert_eq!(
            edge_ms(&measured, &edge("card", Edge::Start)),
            Some(r(100, 1))
        );
        assert_eq!(
            edge_ms(&measured, &edge("card", Edge::End)),
            Some(r(880, 1))
        );
        assert_eq!(edge_ms(&measured, &edge("card", Edge::Peak)), None);
        let peak = EventEdge {
            element: id("card"),
            property: Some(id("x")),
            edge: Edge::Peak,
        };
        assert_eq!(edge_ms(&measured, &peak), Some(r(350, 1)));
    }

    #[test]
    fn rational_differences_are_exact_and_in_lowest_terms() {
        assert_eq!(sub(r(10000, 3), r(3000, 1)), r(1000, 3));
        assert_eq!(sub(r(1, 2), r(1, 2)), r(0, 1));
        assert_eq!(sub(r(1, 3), r(1, 2)), r(-1, 6));
        assert_eq!(cmp(&r(1, 3), &r(2, 6)), Ordering::Equal);
        assert_eq!(ms(r(10000, 3)), "3333.33");
        assert_eq!(ms(r(-50, 1)), "-50");
    }

    #[test]
    fn the_route_gate_wants_three_unique_routes_and_one_low() {
        let route = |name: &str, typicality: Typicality| Route {
            id: id(name),
            premise: Description::new("p").expect("grammar"),
            metaphor: Description::new("m").expect("grammar"),
            narrative_contract: Description::new("n").expect("grammar"),
            typicality,
            why: Description::new("w").expect("grammar"),
        };
        let brief = ContentHash::new("0".repeat(64)).expect("grammar");
        let set = |routes: Vec<Route>| Routes {
            brief: brief.clone(),
            routes,
        };
        assert_eq!(
            set(vec![
                route("a", Typicality::High),
                route("b", Typicality::Mid),
                route("c", Typicality::Low)
            ])
            .check(),
            Ok(())
        );
        assert_eq!(
            set(vec![route("a", Typicality::Low)]).check(),
            Err(RouteError::Count(1))
        );
        assert_eq!(
            set(vec![
                route("a", Typicality::High),
                route("b", Typicality::Mid),
                route("c", Typicality::High)
            ])
            .check(),
            Err(RouteError::NoLowTypicality)
        );
        assert_eq!(
            set(vec![
                route("a", Typicality::Low),
                route("a", Typicality::Mid),
                route("c", Typicality::High)
            ])
            .check(),
            Err(RouteError::DuplicateId(id("a")))
        );
    }

    #[test]
    fn the_words_this_module_writes_obey_the_grammars() {
        for word in ["offset", "present", "start", "curve"] {
            assert!(Id::new(word).is_ok(), "{word}");
        }
        let long = "x".repeat(600);
        assert_eq!(description(long).as_str().chars().count(), 500);
    }
}
