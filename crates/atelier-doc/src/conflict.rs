//! The conflict reports: time (`spec/03` §7.4–§7.5) and space (`spec/03` §10.6).
//! `atelier-solver` fills them; they live here because a [`crate::Rejection`] carries them back
//! to the sender, and `packages/types` is generated from this crate (ADR 0027).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::json::Value;
use crate::model::Time;
use crate::scalar::Id;

/// Why the constraints cannot all hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConflictCode {
    /// A positive cycle among the constraints themselves (`spec/03` §6).
    Infeasible,
    /// A snap's grid point cannot be reached (`spec/03` §5).
    SnapBlocked,
}

/// An exact time in milliseconds, in lowest terms; `den ≥ 1` (`spec/01` §6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rational {
    /// Numerator.
    pub num: i64,
    /// Denominator.
    pub den: i64,
}

/// The smallest positive cycle and what would break it (`spec/03` §7.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Conflict {
    /// `infeasible` or `snap_blocked`.
    pub code: ConflictCode,
    /// The missing time: the cycle's total weight, > 0.
    pub excess_ms: Rational,
    /// The cycle, from its byte-order smallest anchor, in edge direction.
    pub cycle: Vec<CycleEdge>,
    /// The snap that could not be placed; only for `snap_blocked`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snap: Option<SnapAttempt>,
    /// Single changes that break this cycle, by edge (`spec/03` §7.5).
    pub remedies: Vec<Remedy>,
}

/// One edge of the cycle: `to ≥ from + bound_ms`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CycleEdge {
    /// The anchor the bound starts from.
    pub from: String,
    /// The bounded anchor.
    pub to: String,
    /// The bound.
    pub bound_ms: Rational,
    /// Every rule or constraint that gives this bound, by priority, then label bytes
    /// (`spec/03` §7.2): `constraint:<id>`, `timing:<node>`, `reading:<node>`…
    pub sources: Vec<String>,
}

/// The smallest positive cycle among the spatial constraints of one axis and what would
/// break it (`spec/03` §10.6): the time report's language, in pixels.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpaceConflict {
    /// The missing room: the cycle's total weight, > 0.
    pub excess_px: Rational,
    /// The cycle, from its byte-order smallest anchor, in edge direction.
    pub cycle: Vec<SpaceEdge>,
    /// Single changes that break this cycle, by edge.
    pub remedies: Vec<Remedy>,
}

/// One edge of a spatial cycle: `to ≥ from + bound_px`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpaceEdge {
    /// The anchor the bound starts from.
    pub from: String,
    /// The bounded anchor.
    pub to: String,
    /// The bound, in design pixels.
    pub bound_px: Rational,
    /// Every rule or constraint that gives this bound, by priority, then label bytes:
    /// `constraint:<id>`, `position:<layer>.<x|y>`, `canvas:<line>`.
    pub sources: Vec<String>,
}

/// The snap a `snap_blocked` report is about.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SnapAttempt {
    /// The `snap` constraint.
    pub constraint: Id,
    /// The anchor's value before snapping.
    pub natural_ms: Rational,
    /// The grid point it was tried at.
    pub candidate_ms: Rational,
}

/// What would break the cycle at one edge. Any one option is enough for this cycle; solving
/// again may show another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Remedy {
    /// The edge, an index into `cycle`.
    pub edge: i64,
    /// The edge's only source.
    pub source: String,
    /// Alternatives, each a single change.
    pub options: Vec<Fix>,
}

/// One change to the document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fix {
    /// The place it changes (`spec/04` §3).
    pub path: String,
    /// The change.
    pub change: Change,
}

/// The kinds of change a remedy proposes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    /// Remove the constraint at `path`.
    Remove,
    /// Write this value at `path`.
    Set(Value),
    /// Make the time at `path` this or less.
    AtMost(Time),
    /// Make the time at `path` this or more.
    AtLeast(Time),
    /// Keep the `fixed` timing at `path`; make its duration this or less.
    FixedAtMost(Time),
    /// Keep the `fixed` timing at `path`; make its duration this or more.
    FixedAtLeast(Time),
    /// Make the millisecond count at `path` (`at_ms`) this or less.
    AtMostMs(i64),
    /// Make the millisecond count at `path` (`at_ms`) this or more.
    AtLeastMs(i64),
    /// Make the pixel count at `path` this or less: an integer field (`delta_px`, `min_px`)
    /// or a `px` parameter's value.
    AtMostPx(i64),
    /// Make the pixel count at `path` this or more.
    AtLeastPx(i64),
    /// Choose a spring token for the curve at `path` whose T is this many ms or less.
    SpringAtMost(i64),
    /// Choose a spring token for the curve at `path` whose T is this many ms or more.
    SpringAtLeast(i64),
    /// Shorten the text at `path`.
    ShortenText(Shorten),
}

/// How much shorter a text must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Shorten {
    /// At least this many Unicode scalar values fewer.
    pub by: i64,
    /// So at most this many.
    pub to_at_most: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::de::from_value;
    use crate::ser::to_value;

    #[test]
    fn every_change_round_trips() {
        let r = |num, den| Rational { num, den };
        let fix = |change| Fix {
            path: "constraints/a".into(),
            change,
        };
        let conflict = Conflict {
            code: ConflictCode::SnapBlocked,
            excess_ms: r(1000, 3),
            cycle: vec![CycleEdge {
                from: "film.start".into(),
                to: "s2.start".into(),
                bound_ms: r(-2000, 3),
                sources: vec!["constraint:a".into(), "timing:s2".into()],
            }],
            snap: Some(SnapAttempt {
                constraint: Id::new("a").unwrap(),
                natural_ms: r(0, 1),
                candidate_ms: r(2000, 3),
            }),
            remedies: vec![Remedy {
                edge: 0,
                source: "constraint:a".into(),
                options: vec![
                    fix(Change::Remove),
                    fix(Change::Set(Value::String("beat".into()))),
                    fix(Change::AtMost(Time::ms(-5))),
                    fix(Change::AtLeast(Time::beats(5, 1))),
                    fix(Change::FixedAtMost(Time::ms(0))),
                    fix(Change::FixedAtLeast(Time::beats(1, 2))),
                    fix(Change::AtMostMs(1)),
                    fix(Change::AtLeastMs(2)),
                    fix(Change::AtMostPx(-76)),
                    fix(Change::AtLeastPx(8)),
                    fix(Change::SpringAtMost(3)),
                    fix(Change::SpringAtLeast(4)),
                    fix(Change::ShortenText(Shorten {
                        by: 4,
                        to_at_most: 22,
                    })),
                ],
            }],
        };
        let value = to_value(&conflict).unwrap();
        let back: Conflict = from_value(&value).unwrap();
        assert_eq!(back, conflict);
        let Some(Value::Array(remedies)) = value.get("remedies") else {
            panic!("remedies is an array");
        };
        let Some(Value::Array(options)) = remedies[0].get("options") else {
            panic!("options is an array");
        };
        assert_eq!(
            options[0].get("change"),
            Some(&Value::String("remove".into()))
        );
    }
}
