//! Which paths can be written, and writing them (`spec/04` §3).
//!
//! The state is a [`Value`] tree, so `set` and `unset` walk it with a description of the
//! document's shape. Records whose fields depend on `kind` read the entry's current `kind`.
//! Atomic values (`Time`, `Timing`, `PropValue`, `fps`, `canvas`, a keyframe's `at`, every
//! array) are written whole. The shape mirrors the types in [`crate::model`]; a test sets
//! every path of the example documents to its own value to keep the two in step.

use std::collections::BTreeMap;

use crate::error::Code;
use crate::json::Value;
use crate::scalar::Path;

/// One field of a record.
struct Field {
    name: &'static str,
    required: bool,
    writable: bool,
    shape: Shape,
}

#[derive(Clone, Copy)]
enum Shape {
    /// A leaf or a value written whole.
    Atomic,
    /// A record with fixed fields.
    Record(&'static [Field]),
    /// A record whose fields depend on its `kind`.
    Tagged(&'static [(&'static str, &'static [Field])]),
    /// A map; `entries` says whether `map/<key>` itself can be written.
    Map { entries: bool, of: &'static Shape },
}

const fn f(name: &'static str, shape: Shape) -> Field {
    Field {
        name,
        required: true,
        writable: true,
        shape,
    }
}

const fn optional(name: &'static str, shape: Shape) -> Field {
    Field {
        name,
        required: false,
        writable: true,
        shape,
    }
}

const fn fixed(name: &'static str) -> Field {
    Field {
        name,
        required: true,
        writable: false,
        shape: Shape::Atomic,
    }
}

const A: Shape = Shape::Atomic;
const ATOMIC_MAP: Shape = Shape::Map {
    entries: true,
    of: &A,
};

const TEMPO: Shape = Shape::Record(&[f("bpm_milli", A), f("origin_ms", A), f("beats_per_bar", A)]);
const SHUTTER: Shape = Shape::Record(&[f("angle_mdeg", A)]);
const GRAIN: Shape = Shape::Record(&[f("sigma_milli", A), f("seed", A)]);
const TRANSITION: Shape = Shape::Record(&[
    f("bond", A),
    optional("via", A),
    f("overlap", A),
    f("cause", A),
]);
const MOTION: Shape = Shape::Record(&[
    f("role", A),
    f("curve", A),
    optional("duration", A),
    f("cause", A),
    f("props", ATOMIC_MAP),
]);
const KEYFRAME: Shape = Shape::Record(&[
    f("property", A),
    f("at", A),
    f("value", A),
    optional("from", A),
    optional("curve", A),
]);
/// A camera keyframe has a layer keyframe's fields (`spec/02` §1.1).
const CAMERA: Shape = Shape::Record(&[f(
    "keyframes",
    Shape::Map {
        entries: true,
        of: &KEYFRAME,
    },
)]);

const NODE: Shape = Shape::Tagged(&[
    (
        "film",
        &[
            fixed("kind"),
            f("genre", A),
            f("narrative_contract", A),
            f("language", A),
            f("canvas", A),
            f("fps", A),
            f("background", A),
            optional("tempo", TEMPO),
            optional("shutter", SHUTTER),
            optional("grain", GRAIN),
            optional("camera", CAMERA),
            f("timing", A),
            f("arrange", A),
        ],
    ),
    (
        "scene",
        &[
            fixed("kind"),
            fixed("parent"),
            fixed("order"),
            f("intent", A),
            f("product_truth", A),
            optional("ui_source", A),
            optional("transition_in", TRANSITION),
            f("timing", A),
            f("arrange", A),
        ],
    ),
    (
        "group",
        &[
            fixed("kind"),
            fixed("parent"),
            fixed("order"),
            f("timing", A),
            f("arrange", A),
        ],
    ),
    (
        "layer",
        &[
            fixed("kind"),
            fixed("parent"),
            fixed("order"),
            f("use", A),
            f("text_role", A),
            f("timing", A),
            f("props", ATOMIC_MAP),
            f(
                "motions",
                Shape::Map {
                    entries: true,
                    of: &MOTION,
                },
            ),
            f(
                "keyframes",
                Shape::Map {
                    entries: true,
                    of: &KEYFRAME,
                },
            ),
            optional("depth_milli", A),
        ],
    ),
]);

const CONSTRAINT: Shape = Shape::Tagged(&[
    (
        "order",
        &[
            fixed("kind"),
            f("from", A),
            f("to", A),
            f("min_gap", A),
            f("cause", A),
        ],
    ),
    (
        "offset",
        &[
            fixed("kind"),
            f("from", A),
            f("to", A),
            f("delta", A),
            f("cause", A),
        ],
    ),
    (
        "snap",
        &[
            fixed("kind"),
            f("anchor", A),
            f("grid", A),
            f("shift", A),
            f("cause", A),
        ],
    ),
    (
        "pin",
        &[fixed("kind"), f("anchor", A), f("at_ms", A), f("cause", A)],
    ),
    (
        "align",
        &[
            fixed("kind"),
            f("from", A),
            f("to", A),
            f("delta_px", A),
            f("cause", A),
        ],
    ),
    (
        "gap",
        &[
            fixed("kind"),
            f("from", A),
            f("to", A),
            f("min_px", A),
            f("cause", A),
        ],
    ),
]);

const TOKEN: Shape = Shape::Tagged(&[
    (
        "spring",
        &[
            fixed("kind"),
            f("duration_ms", A),
            f("bounce_milli", A),
            f("source", A),
        ],
    ),
    (
        "bezier",
        &[
            fixed("kind"),
            f("x1_milli", A),
            f("y1_milli", A),
            f("x2_milli", A),
            f("y2_milli", A),
            f("min_ms", A),
            f("max_ms", A),
            f("source", A),
        ],
    ),
    (
        "exp_in",
        &[
            fixed("kind"),
            f("tau_ms", A),
            f("min_ms", A),
            f("max_ms", A),
            f("source", A),
        ],
    ),
    (
        "linear",
        &[
            fixed("kind"),
            f("min_ms", A),
            f("max_ms", A),
            f("source", A),
        ],
    ),
    ("color", &[fixed("kind"), f("srgb", A), f("source", A)]),
    ("palette", &[fixed("kind"), f("srgb", A), f("source", A)]),
    (
        "type",
        &[
            fixed("kind"),
            f("font", A),
            f("size_px", A),
            f("weight", A),
            f("tracking_milli_em", A),
            f("line_height_milli", A),
            f("source", A),
        ],
    ),
]);

const ASSET: Shape = Shape::Record(&[fixed("kind"), optional("hash", A), f("note", A)]);
const LOCK: Shape = Shape::Record(&[f("path", A), f("cause", A)]);

/// `schema` changes only by `migrate_schema`; `nodes` and `nodes/<id>` only by the node
/// operations.
const ROOT: Shape = Shape::Record(&[
    fixed("schema"),
    Field {
        name: "nodes",
        required: true,
        writable: false,
        shape: Shape::Map {
            entries: false,
            of: &NODE,
        },
    },
    f(
        "constraints",
        Shape::Map {
            entries: true,
            of: &CONSTRAINT,
        },
    ),
    f(
        "tokens",
        Shape::Map {
            entries: true,
            of: &TOKEN,
        },
    ),
    f(
        "assets",
        Shape::Map {
            entries: true,
            of: &ASSET,
        },
    ),
    f(
        "locks",
        Shape::Map {
            entries: true,
            of: &LOCK,
        },
    ),
]);

/// The object that holds the target, the target's key, and what the target is.
type Resolved<'v> = (&'v mut BTreeMap<String, Value>, String, Target);

/// Where a path ends.
enum Target {
    /// A record field.
    Field { required: bool },
    /// A map entry.
    Entry,
}

/// Resolves `path` against the shape and the current state. `Ok(None)` means the parent of
/// the target does not exist.
fn resolve<'v>(state: &'v mut Value, path: &Path) -> Result<Option<Resolved<'v>>, Code> {
    let segments: Vec<&str> = path.segments().collect();
    let Some((last, init)) = segments.split_last() else {
        return Err(Code::UnwritablePath);
    };
    let mut shape = ROOT;
    let mut current = Some(state);
    for (i, seg) in segments.iter().enumerate() {
        let is_last = i == init.len();
        let container = current.and_then(Value::as_object_mut);
        let (next_shape, target) = match shape {
            Shape::Atomic => return Err(Code::UnwritablePath),
            Shape::Record(fields) => field(fields, seg, is_last)?,
            Shape::Tagged(variants) => {
                // A missing parent leaves the kind unknown; that is "no parent", not a bad path.
                let Some(kind) = container
                    .as_ref()
                    .and_then(|c| c.get("kind"))
                    .and_then(Value::as_str)
                else {
                    return Ok(None);
                };
                let Some((_, fields)) = variants.iter().find(|(k, _)| *k == kind) else {
                    return Err(Code::UnwritablePath);
                };
                field(fields, seg, is_last)?
            }
            Shape::Map { entries, of } => {
                if is_last && !entries {
                    return Err(Code::UnwritablePath);
                }
                (*of, Target::Entry)
            }
        };
        if is_last {
            return Ok(container.map(|c| (c, (*last).to_owned(), target)));
        }
        shape = next_shape;
        current = container.and_then(|c| c.get_mut(*seg));
    }
    Err(Code::UnwritablePath)
}

/// The field `name`; as the path's target it must also be writable.
fn field(fields: &'static [Field], name: &str, target: bool) -> Result<(Shape, Target), Code> {
    match fields.iter().find(|f| f.name == name) {
        Some(f) if f.writable || !target => Ok((
            f.shape,
            Target::Field {
                required: f.required,
            },
        )),
        _ => Err(Code::UnwritablePath),
    }
}

/// `set`: writes `value` at `path`, adding a map entry if needed.
///
/// # Errors
///
/// `unwritable_path` if the path cannot be written or its parent does not exist.
pub(crate) fn set(state: &mut Value, path: &Path, value: Value) -> Result<(), Code> {
    match resolve(state, path)? {
        Some((container, key, _)) => {
            container.insert(key, value);
            Ok(())
        }
        None => Err(Code::UnwritablePath),
    }
}

/// `unset`: removes an optional field or a map entry; nothing to remove is a no-op.
///
/// # Errors
///
/// `required_field` for a required field, `unwritable_path` for a path that cannot be
/// written.
pub(crate) fn unset(state: &mut Value, path: &Path) -> Result<(), Code> {
    match resolve(state, path)? {
        Some((_, _, Target::Field { required: true })) => Err(Code::RequiredField),
        Some((container, key, _)) => {
            container.remove(&key);
            Ok(())
        }
        None => Ok(()),
    }
}
