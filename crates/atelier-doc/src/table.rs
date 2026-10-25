//! The table asset (`spec/02` §8.1, schema 2): `atelier.table@1`. A table is canonical JSON
//! (`spec/01` §7) with typed columns and exact decimals; its asset hash is the plain BLAKE3 of
//! those bytes (`spec/05` §2). The document never holds the bytes: whoever provides the asset
//! (editor, brain, asset store) and whoever reads it (evaluator, linter) checks them here.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use crate::de::{self, DeError, coded, from_value};
use crate::error::{Code, Issue, Issues};
use crate::json::{self, Value};
use crate::model::{Asset, AssetKind};
use crate::scalar::{ContentHash, Id, Text};

/// The format's only name and version.
pub const TABLE_FORMAT: &str = "atelier.table@1";

/// The most columns a table has.
pub const MAX_COLUMNS: usize = 64;
/// The most rows a table has.
pub const MAX_ROWS: usize = 65_536;
/// The most decimal places a number column has.
pub const MAX_SCALE: i64 = 9;

/// A table in `atelier.table@1`: as its bytes hold it, and as a logic module receives it
/// (ADR 0089).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Table {
    /// The columns, in order; 1–64, ids unique.
    pub columns: Vec<Column>,
    /// Always `atelier.table@1`.
    pub format: TableFormat,
    /// The rows, in order; 1–65 536, each with one cell per column.
    pub rows: Vec<Vec<Cell>>,
}

/// The format marker; one value today.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub enum TableFormat {
    /// `atelier.table@1`.
    #[serde(rename = "atelier.table@1")]
    V1,
}

impl<'de> Deserialize<'de> for TableFormat {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<TableFormat, D::Error> {
        let s = String::deserialize(d)?;
        if s == TABLE_FORMAT {
            Ok(TableFormat::V1)
        } else {
            Err(coded(
                Code::SchemaVersion,
                format_args!("table format `{s}` is not one this engine knows"),
            ))
        }
    }
}

/// A column: its name and the kind of its cells.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Column {
    /// User-visible text.
    Text(TextColumn),
    /// Exact decimals: a cell `n` is `n · 10^−scale`.
    Number(NumberColumn),
}

impl<'de> Deserialize<'de> for Column {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Column, D::Error> {
        de::tagged(
            d,
            "kind",
            None,
            &["text", "number"],
            |kind, rest| match kind {
                "text" => from_value(rest).map(Column::Text),
                _ => from_value(rest).map(Column::Number),
            },
        )
    }
}

impl Column {
    /// The column's name.
    #[must_use]
    pub fn id(&self) -> &Id {
        match self {
            Column::Text(c) => &c.id,
            Column::Number(c) => &c.id,
        }
    }
}

/// A text column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TextColumn {
    /// The name primitives refer to.
    pub id: Id,
}

/// A number column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NumberColumn {
    /// The name primitives refer to.
    pub id: Id,
    /// Decimal places, 0–9: with `scale` 1, the cell `125` is 12.5.
    pub scale: i64,
}

/// One cell: text in a text column, an integer in a number column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Cell {
    /// A text column's cell.
    Text(Text),
    /// A number column's cell: the decimal's digits.
    Number(i64),
}

impl<'de> Deserialize<'de> for Cell {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Cell, D::Error> {
        let value = Value::deserialize(d)?;
        let read = || match &value {
            Value::Int(n) => Ok(Cell::Number(*n)),
            Value::String(_) => from_value(&value).map(Cell::Text),
            other => Err(DeError::new(
                Code::WrongType,
                format!("a cell is text or an integer, not {}", other.type_name()),
            )),
        };
        read().map_err(DeError::reraise)
    }
}

/// Parses table bytes: the document's parse rules, canonical bytes, then the format's rules.
///
/// # Errors
///
/// Parsing stops at the first error (`spec/01` §8), as does `not_canonical`; the format's
/// rules (`range`, `duplicate_id`, `wrong_type` for a cell of the wrong kind) are all
/// collected and ordered by path, then code.
pub fn parse_table(bytes: &[u8]) -> Result<Table, Issues> {
    let value = json::parse(bytes).map_err(Issues::one)?;
    if json::encode(&value) != bytes {
        return Err(Issues::one(Issue::new(
            Code::NotCanonical,
            "",
            "the bytes are not the canonical encoding (spec/01 §7)",
        )));
    }
    let table: Table = from_value(&value).map_err(|e| Issues::one(e.into_issue()))?;
    match Issues::collect(check(&table)) {
        Some(issues) => Err(issues),
        None => Ok(table),
    }
}

/// The format's rules on a typed table.
fn check(table: &Table) -> Vec<Issue> {
    let mut out = Vec::new();
    if !(1..=MAX_COLUMNS).contains(&table.columns.len()) {
        out.push(Issue::new(
            Code::Range,
            "columns",
            format!("{} columns; 1–{MAX_COLUMNS} allowed", table.columns.len()),
        ));
    }
    let mut seen = BTreeSet::new();
    for (i, column) in table.columns.iter().enumerate() {
        if !seen.insert(column.id()) {
            out.push(Issue::new(
                Code::DuplicateId,
                format!("columns/{i}/id"),
                format!("column `{}` is named twice", column.id()),
            ));
        }
        if let Column::Number(c) = column
            && !(0..=MAX_SCALE).contains(&c.scale)
        {
            out.push(Issue::new(
                Code::Range,
                format!("columns/{i}/scale"),
                format!("scale is {}; 0–{MAX_SCALE} allowed", c.scale),
            ));
        }
    }
    if !(1..=MAX_ROWS).contains(&table.rows.len()) {
        out.push(Issue::new(
            Code::Range,
            "rows",
            format!("{} rows; 1–{MAX_ROWS} allowed", table.rows.len()),
        ));
    }
    for (r, row) in table.rows.iter().enumerate() {
        if row.len() != table.columns.len() {
            out.push(Issue::new(
                Code::Range,
                format!("rows/{r}"),
                format!(
                    "{} cells; the table has {} columns",
                    row.len(),
                    table.columns.len()
                ),
            ));
            continue;
        }
        for (c, (cell, column)) in row.iter().zip(&table.columns).enumerate() {
            let fits = matches!(
                (cell, column),
                (Cell::Text(_), Column::Text(_)) | (Cell::Number(_), Column::Number(_))
            );
            if !fits {
                out.push(Issue::new(
                    Code::WrongType,
                    format!("rows/{r}/{c}"),
                    format!("column `{}` holds {}", column.id(), kind_name(column)),
                ));
            }
        }
    }
    out
}

fn kind_name(column: &Column) -> &'static str {
    match column {
        Column::Text(_) => "text",
        Column::Number(_) => "integers",
    }
}

/// Checks table bytes against the asset slot that names them, then parses them.
///
/// # Errors
///
/// `wrong_type` if the slot is not a `table`; `dangling_reference` if it has no hash yet or
/// the bytes do not hash to it; otherwise what [`parse_table`] reports.
pub fn verify_table(slot: &Asset, bytes: &[u8]) -> Result<Table, Issues> {
    let one = |code, detail: String| Err(Issues::one(Issue::new(code, "", detail)));
    if slot.kind != AssetKind::Table {
        return one(Code::WrongType, "the asset is not a table".into());
    }
    let Some(hash) = &slot.hash else {
        return one(
            Code::DanglingReference,
            "the table is asked for but not provided".into(),
        );
    };
    let actual = ContentHash::of(bytes);
    if &actual != hash {
        return one(
            Code::DanglingReference,
            format!("the bytes hash to {actual}, the slot names {hash}"),
        );
    }
    parse_table(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scalar::Description;

    const SMALL: &str = r#"{"columns":[{"id":"quarter","kind":"text"},{"id":"revenue","kind":"number","scale":1}],"format":"atelier.table@1","rows":[["Ç1",125],["Ç2",180]]}"#;

    fn code(bytes: &str) -> Code {
        parse_table(bytes.as_bytes()).unwrap_err().code()
    }

    #[test]
    fn a_small_table_reads_and_writes_back_its_bytes() {
        let table = parse_table(SMALL.as_bytes()).unwrap();
        assert_eq!(table.columns.len(), 2);
        assert_eq!(table.rows[1][1], Cell::Number(180));
        let back = json::encode(&crate::ser::to_value(&table).unwrap());
        assert_eq!(back, SMALL.as_bytes());
    }

    #[test]
    fn every_rule_has_its_code() {
        let spaced = SMALL.replacen(':', ": ", 1);
        assert_eq!(code(&spaced), Code::NotCanonical);
        assert_eq!(
            code(&SMALL.replace("atelier.table@1", "atelier.table@2")),
            Code::SchemaVersion
        );
        assert_eq!(
            code(&SMALL.replace(r#","scale":1"#, "")),
            Code::MissingField
        );
        assert_eq!(
            code(&SMALL.replace(r#""scale":1"#, r#""scale":10"#)),
            Code::Range
        );
        assert_eq!(
            code(&SMALL.replace(r#""revenue""#, r#""quarter""#)),
            Code::DuplicateId
        );
        assert_eq!(code(&SMALL.replace(",125]", "]")), Code::Range);
        assert_eq!(code(&SMALL.replace("125", r#""12,5""#)), Code::WrongType);
        assert_eq!(code(&SMALL.replace(r#""Ç1""#, "1")), Code::WrongType);
        assert_eq!(code(&SMALL.replace("125", "true")), Code::WrongType);
        assert_eq!(code(&SMALL.replace("125", "12.5")), Code::NotInteger);
        assert_eq!(code(&SMALL.replace("125", "null")), Code::Null);
        assert_eq!(
            code(&SMALL.replace(r#"[["Ç1",125],["Ç2",180]]"#, "[]")),
            Code::Range
        );
        assert_eq!(
            code(&SMALL.replace(r#""Ç1""#, "\"C\u{327}1\"")),
            Code::NotNfc
        );
    }

    #[test]
    fn the_slot_must_name_these_bytes() {
        let mut slot = Asset {
            kind: AssetKind::Table,
            hash: Some(ContentHash::of(SMALL.as_bytes())),
            note: Description::new("Çeyrek gelir").unwrap(),
        };
        assert!(verify_table(&slot, SMALL.as_bytes()).is_ok());
        let other = SMALL.replace("180", "181");
        assert_eq!(
            verify_table(&slot, other.as_bytes()).unwrap_err().code(),
            Code::DanglingReference
        );
        slot.hash = None;
        assert_eq!(
            verify_table(&slot, SMALL.as_bytes()).unwrap_err().code(),
            Code::DanglingReference
        );
        slot.kind = AssetKind::Image;
        assert_eq!(
            verify_table(&slot, SMALL.as_bytes()).unwrap_err().code(),
            Code::WrongType
        );
    }
}
