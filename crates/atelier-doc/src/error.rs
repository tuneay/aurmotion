//! Rejection codes and issues (`spec/01` §8, `spec/02` §11, `spec/04` §4).

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::conflict::{Conflict, SpaceConflict};
use crate::scalar::Uuid;

macro_rules! codes {
    ($($(#[$doc:meta])* $variant:ident = $name:literal,)*) => {
        /// Every rejection code of the specification. The serialized name is the spec's name.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
        #[serde(rename_all = "snake_case")]
        pub enum Code {
            $($(#[$doc])* $variant,)*
        }

        impl Code {
            /// Every code, in the order the specification lists them.
            pub const ALL: &[Code] = &[$(Code::$variant,)*];

            /// The code as the specification writes it.
            #[must_use]
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Code::$variant => $name,)*
                }
            }

            /// The code for a spec name, if there is one.
            #[must_use]
            pub fn from_name(name: &str) -> Option<Code> {
                match name {
                    $($name => Some(Code::$variant),)*
                    _ => None,
                }
            }
        }
    };
}

codes! {
    /// Invalid JSON or UTF-8, an unpaired surrogate escape, or nesting deeper than 64.
    Syntax = "syntax",
    /// A value of the wrong JSON type, an undefined `kind`/`mode`/enum value, or a malformed
    /// single-key union.
    WrongType = "wrong_type",
    /// The same key twice in one object.
    DuplicateKey = "duplicate_key",
    /// A record field the schema does not define.
    UnknownField = "unknown_field",
    /// A required field is absent.
    MissingField = "missing_field",
    /// A `null` value.
    Null = "null",
    /// A fractional or exponent number, or `-0`.
    NotInteger = "not_integer",
    /// An integer outside ±(2⁵³ − 1).
    IntRange = "int_range",
    /// Text that is not in NFC.
    NotNfc = "not_nfc",
    /// A forbidden or, in Unicode 16.0.0, unassigned code point.
    ForbiddenChar = "forbidden_char",
    /// An identifier or formatted string that breaks its grammar.
    SyntaxId = "syntax_id",
    /// A rational that is not in lowest terms.
    NotReduced = "not_reduced",
    /// Bytes that parse but are not the canonical encoding (a table asset, `spec/02` §8.1).
    NotCanonical = "not_canonical",
    /// A schema version this engine does not know, a record for another version, or a
    /// construct of a later version in an earlier one (`spec/02` §0).
    SchemaVersion = "schema_version",
    /// The root node is missing or malformed.
    Root = "root",
    /// The parent chain loops or does not reach the root.
    TreeCycle = "tree_cycle",
    /// A parent kind the node kind does not allow.
    KindParent = "kind_parent",
    /// Two siblings share an `order`.
    DuplicateOrder = "duplicate_order",
    /// `fill` on the root or under a `sequence` parent.
    FillNotAllowed = "fill_not_allowed",
    /// `transition_in` where it cannot be.
    TransitionPosition = "transition_position",
    /// `transition_in.via` out of scope, or present/absent against `bond`.
    ViaScope = "via_scope",
    /// A reference to something that does not exist or has the wrong kind.
    DanglingReference = "dangling_reference",
    /// A primitive the contract does not know (A1.4).
    UnknownPrimitive = "unknown_primitive",
    /// A motion slot the primitive does not declare (A1.4).
    UnknownSlot = "unknown_slot",
    /// A parameter outside the primitive's schema (A1.4).
    PropSchema = "prop_schema",
    /// More than one `enter` or `exit` on a layer.
    RoleDuplicate = "role_duplicate",
    /// `duration` on a spring motion, or missing on any other.
    DurationRule = "duration_rule",
    /// A motion duration outside its token's range.
    DurationRange = "duration_range",
    /// `from` without `curve` or the reverse, or a spring `curve`.
    KeyframeCurve = "keyframe_curve",
    /// A beat duration or a `snap` without a tempo.
    TempoMissing = "tempo_missing",
    /// A value outside its field's range, text length included.
    Range = "range",
    /// A fixed reading window shorter than the text's hard reading time (A1.4).
    ReadingWindow = "reading_window",
    /// A spatial constraint whose two ends are on different axes (`spec/03` §10.1).
    SpaceAxis = "space_axis",
    /// A spatial anchor whose position hand-pinned keyframes manage (`spec/02` §11).
    SpaceKeyframed = "space_keyframed",
    /// An `align` that places a canvas line, or a position no root reaches (`spec/03` §10.5).
    SpacePlacement = "space_placement",
    /// An agent record touches a locked path.
    Locked = "locked",
    /// An actor that may not send this operation.
    ActorNotAllowed = "actor_not_allowed",
    /// `insert_node` for an id that exists.
    DuplicateId = "duplicate_id",
    /// `move_node` for an id that does not exist.
    NotFound = "not_found",
    /// `move_node` on the root.
    RootImmutable = "root_immutable",
    /// A path that cannot be written, or whose parent does not exist.
    UnwritablePath = "unwritable_path",
    /// `unset` on a required field.
    RequiredField = "required_field",
    /// A `batch` with fewer than two operations, a nested batch or a `migrate_schema`.
    BatchShape = "batch_shape",
    /// The constraints cannot all hold (A1.3).
    Infeasible = "infeasible",
    /// A snap cannot be placed (A1.3).
    SnapBlocked = "snap_blocked",
    /// Two keyframes of one property at the same instant (A1.3).
    KeyframeCollision = "keyframe_collision",
    /// A keyframe outside its node's span (A1.3).
    KeyframeOutsideSpan = "keyframe_outside_span",
    /// A keyframe's `from` is not the one just before it (A1.3).
    KeyframeOrder = "keyframe_order",
    /// An anchor beyond one hour (A1.3).
    TimeRange = "time_range",
    /// The spatial constraints cannot all hold (`spec/03` §10.6).
    SpaceInfeasible = "space_infeasible",
    /// A spatial position beyond ±65 536 px (`spec/03` §10.5).
    SpaceRange = "space_range",
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One finding: what is wrong and where.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Issue {
    /// The rejection code.
    pub code: Code,
    /// Where: a `/`-separated path into the document or record; empty for the root.
    pub path: String,
    /// What, for people and agents. Deterministic text; never part of a hash.
    pub detail: String,
}

impl Issue {
    /// An issue at `path`.
    pub fn new(code: Code, path: impl Into<String>, detail: impl Into<String>) -> Issue {
        Issue {
            code,
            path: path.into(),
            detail: detail.into(),
        }
    }
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.path.is_empty() {
            write!(f, "{}: {}", self.code, self.detail)
        } else {
            write!(f, "{} at {}: {}", self.code, self.path, self.detail)
        }
    }
}

/// A non-empty, deterministically ordered list of issues (`spec/04` §4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issues(Vec<Issue>);

impl Issues {
    /// A single issue, as parsing reports it.
    #[must_use]
    pub fn one(issue: Issue) -> Issues {
        Issues(vec![issue])
    }

    /// Sorts by path, then code, in byte order; `None` if there is nothing to report.
    #[must_use]
    pub fn collect(mut issues: Vec<Issue>) -> Option<Issues> {
        if issues.is_empty() {
            return None;
        }
        issues.sort_by(|a, b| {
            (
                a.path.as_bytes(),
                a.code.as_str().as_bytes(),
                a.detail.as_bytes(),
            )
                .cmp(&(
                    b.path.as_bytes(),
                    b.code.as_str().as_bytes(),
                    b.detail.as_bytes(),
                ))
        });
        issues.dedup();
        Some(Issues(issues))
    }

    /// The code of the first issue: the rejection's code.
    #[must_use]
    pub fn code(&self) -> Code {
        self.0.first().map_or(Code::Syntax, |i| i.code)
    }

    /// All issues, in order.
    #[must_use]
    pub fn as_slice(&self) -> &[Issue] {
        &self.0
    }

    /// All issues, in order.
    #[must_use]
    pub fn into_vec(self) -> Vec<Issue> {
        self.0
    }
}

impl fmt::Display for Issues {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, issue) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str("; ")?;
            }
            write!(f, "{issue}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Issues {}

/// What the sender of a rejected record gets back (`spec/04` §4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rejection {
    /// The rejected record.
    pub op_id: Uuid,
    /// The rejection code: the first issue's code.
    pub code: Code,
    /// Every issue found, ordered by path, then code.
    pub issues: Vec<Issue>,
    /// The conflict report, for `infeasible` and `snap_blocked` (`spec/03` §7.4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conflict: Option<Box<Conflict>>,
    /// The spatial conflict report, for `space_infeasible` (`spec/03` §10.6).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub space_conflict: Option<Box<SpaceConflict>>,
}

impl Rejection {
    /// The rejection of `op_id` for `issues`.
    #[must_use]
    pub fn new(op_id: Uuid, issues: Issues) -> Rejection {
        Rejection {
            op_id,
            code: issues.code(),
            issues: issues.into_vec(),
            conflict: None,
            space_conflict: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_serde() {
        for &code in Code::ALL {
            let value = crate::ser::to_value(&code).unwrap();
            assert_eq!(value, crate::Value::String(code.as_str().to_owned()));
            assert_eq!(Code::from_name(code.as_str()), Some(code));
        }
    }

    #[test]
    fn issues_sort_by_path_then_code() {
        let issues = Issues::collect(vec![
            Issue::new(Code::Range, "nodes/b", "x"),
            Issue::new(Code::DanglingReference, "nodes/b", "x"),
            Issue::new(Code::Root, "nodes/a", "x"),
        ])
        .unwrap();
        let codes: Vec<_> = issues.as_slice().iter().map(|i| i.code).collect();
        assert_eq!(codes, [Code::Root, Code::DanglingReference, Code::Range]);
        assert_eq!(issues.code(), Code::Root);
    }
}
