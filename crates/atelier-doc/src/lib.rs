//! Intent document: schema, typed operation log, canonical encoding and state hash.
//!
//! The binding definition is `spec/` (schema 1); this crate implements `spec/01`, `02`, `04`
//! and `05`. Where the code and the spec disagree, the code is wrong.
//!
//! - [`parse_document`]: bytes → [`Document`] under the parse rules (`spec/01` §8).
//! - [`validate`]: the structural rules (`spec/02` §11).
//! - [`accept`] and [`Branch`]: the accept pipeline and the log (`spec/04`).
//! - [`State::hash`] and [`Snapshot`]: the state hash (`spec/05` §1).
//!
//! Architecture: `docs/cekirdek-mimari.md` §2–§3, `docs/veri-mimarisi.md` §3.

mod accept;
mod conflict;
mod de;
mod error;
mod hash;
mod json;
mod model;
mod op;
mod path;
mod scalar;
mod schema;
mod ser;
pub mod text;
pub mod time;
mod validate;

pub use accept::{
    Branch, Hooks, Outcome, PrimitiveContracts, ReplayError, Snapshot, Solvability, State,
    Unsolvable, accept, replay,
};
pub use conflict::{
    Change, Conflict, ConflictCode, CycleEdge, Fix, Rational, Remedy, Shorten, SnapAttempt,
};
pub use error::{Code, Issue, Issues, Rejection};
pub use hash::{STATE_HASH_CONTEXT, StateHash};
pub use json::{MAX_DEPTH, MAX_SAFE_INT, Value, encode, encode_pretty, parse};
pub use model::*;
pub use op::{
    Actor, ActorKind, Batch, Hlc, InsertNode, MigrateSchema, MoveNode, Op, Proposal, Record,
    RemoveNode, Set, Unset,
};
pub use scalar::{
    Anchor, ContentHash, Description, Id, Language, Order, Path, PrimitiveRef, Source, Srgb, Text,
    TokenId, Uuid,
};
pub use schema::{json_schema, tidy as tidy_schema};
pub use ser::{SerError, to_value};
pub use validate::validate;

/// Types a parsed value as a document and checks its schema version.
///
/// # Errors
///
/// The first typing error (`wrong_type`, `unknown_field`, `missing_field`, `syntax_id`,
/// `not_reduced`, `range` for text length, `schema_version`…), with its path.
pub fn decode_document(value: &Value) -> Result<Document, Issues> {
    accept::decode(value)
}

/// Parses document bytes: JSON rules, then types (`spec/01` §8). Structural rules are
/// [`validate`]'s.
///
/// # Errors
///
/// The first violation, with the spec's code and its path.
pub fn parse_document(bytes: &[u8]) -> Result<Document, Issues> {
    let value = parse(bytes).map_err(Issues::one)?;
    decode_document(&value)
}

/// Types any parsed value under the same rules as a document's fields: strict typing, unknown
/// fields rejected, the spec's codes and the failing path. Data that sits beside documents,
/// such as the primitive contracts, is read through it.
///
/// # Errors
///
/// The first typing error, with its path.
pub fn from_value<T: serde::de::DeserializeOwned>(value: &Value) -> Result<T, Issue> {
    de::from_value(value).map_err(de::DeError::into_issue)
}

/// Parses a proposal (a record without `seq`).
///
/// # Errors
///
/// The first violation, with the spec's code and its path.
pub fn parse_proposal(bytes: &[u8]) -> Result<Proposal, Issues> {
    let value = parse(bytes).map_err(Issues::one)?;
    de::from_value(&value).map_err(|e| Issues::one(e.into_issue()))
}

/// Parses a log record.
///
/// # Errors
///
/// The first violation, with the spec's code and its path.
pub fn parse_record(bytes: &[u8]) -> Result<Record, Issues> {
    let value = parse(bytes).map_err(Issues::one)?;
    de::from_value(&value).map_err(|e| Issues::one(e.into_issue()))
}

/// The canonical bytes of a document (`spec/01` §7).
///
/// # Errors
///
/// Never for a [`Document`]; see [`to_value`].
pub fn canonical_bytes(doc: &Document) -> Result<Vec<u8>, SerError> {
    to_value(doc).map(|v| encode(&v))
}
