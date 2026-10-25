//! The published primitive contracts, read once from the files built into the engine, and
//! the coherence checks every contract file passes.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use atelier_doc::{Code, Id, Issue, Value, from_value, parse};

use crate::contract::{Contract, Param, Point, Reading, Slot};

/// Every published primitive. A published file never changes; a change is a new version.
const PRIMITIVES: &[(&str, &str)] = &[
    ("burst@1", include_str!("../primitives/burst@1.json")),
    ("cursor@1", include_str!("../primitives/cursor@1.json")),
    ("focus@1", include_str!("../primitives/focus@1.json")),
    (
        "grain_gradient@1",
        include_str!("../primitives/grain_gradient@1.json"),
    ),
    (
        "grain_gradient@2",
        include_str!("../primitives/grain_gradient@2.json"),
    ),
    ("iris@1", include_str!("../primitives/iris@1.json")),
    ("mark@1", include_str!("../primitives/mark@1.json")),
    ("solid@1", include_str!("../primitives/solid@1.json")),
    ("text@1", include_str!("../primitives/text@1.json")),
    ("text@2", include_str!("../primitives/text@2.json")),
    (
        "word_swap@1",
        include_str!("../primitives/word_swap@1.json"),
    ),
];

/// The module files of code-backed primitives: primitive, path relative to the contract file,
/// bytes. A published file never changes; its hash is in the contract.
const MODULES: &[(&str, &str, &[u8])] = &[
    (
        "burst@1",
        "burst@1/logic.ts",
        include_bytes!("../primitives/burst@1/logic.ts"),
    ),
    (
        "burst@1",
        "burst@1/logic.js",
        include_bytes!("../primitives/burst@1/logic.js"),
    ),
    (
        "grain_gradient@2",
        "grain_gradient@2/draw.wgsl",
        include_bytes!("../primitives/grain_gradient@2/draw.wgsl"),
    ),
];

static CONTRACTS: LazyLock<BTreeMap<&'static str, Contract>> = LazyLock::new(|| {
    PRIMITIVES
        .iter()
        .map(|&(id, bytes)| {
            let contract = read_contract(id, bytes)
                .unwrap_or_else(|issue| panic!("the contract of {id} is broken: {issue:?}"));
            (id, contract)
        })
        .collect()
});

/// A published contract by its reference, e.g. `text@1`.
#[must_use]
pub fn contract(primitive: &str) -> Option<&'static Contract> {
    CONTRACTS.get(primitive)
}

/// A module file of a published code-backed primitive, by its path in the contract.
#[must_use]
pub fn module_file(primitive: &str, path: &str) -> Option<&'static [u8]> {
    MODULES
        .iter()
        .find(|&&(p, f, _)| p == primitive && f == path)
        .map(|&(_, _, bytes)| bytes)
}

/// Every published contract, by reference.
pub fn contracts() -> impl Iterator<Item = (&'static str, &'static Contract)> {
    CONTRACTS.iter().map(|(&id, c)| (id, c))
}

fn bad(path: impl Into<String>, detail: impl Into<String>) -> Issue {
    Issue::new(Code::PropSchema, path, detail)
}

/// Reads one contract file and checks it is coherent: every name it uses is declared and of
/// the right type.
///
/// # Errors
///
/// A parse or typing error, or the first incoherence.
pub fn read_contract(id: &str, bytes: &str) -> Result<Contract, Issue> {
    let value: Value = parse(bytes.as_bytes())?;
    let c: Contract = from_value(&value)?;
    if c.id.as_str() != id {
        return Err(bad("id", format!("the file of `{id}` says `{}`", c.id)));
    }
    if c.text_roles.is_empty() {
        return Err(bad("text_roles", "at least one role"));
    }
    params(&c.props, "props", None)?;
    for name in &c.animatable {
        match c.props.get(name) {
            Some(Param::Px(_) | Param::Milli(_) | Param::Mdeg(_)) => {}
            Some(Param::Token(k)) if k.kinds == [crate::TokenKind::Color] => {}
            _ => {
                return Err(bad(
                    format!("animatable/{name}"),
                    "a keyframe holds px, milli, mdeg or a color token: not a parameter of that type",
                ));
            }
        }
    }
    for (name, slot) in &c.slots {
        self::slot(&c, name, slot)?;
    }
    reading(&c)?;
    for (name, rule) in &c.rules {
        let p = format!("rules/{name}");
        for (end, point) in [("from", &rule.from), ("to", &rule.to)] {
            point_ok(&c, point, &format!("{p}/{end}"))?;
        }
        if !matches!(c.props.get(&rule.bound.param), Some(Param::Time(_))) {
            return Err(bad(format!("{p}/bound/param"), "not a time parameter"));
        }
        if let Some(list) = &rule.bound.times_len {
            list_param(&c, list, &format!("{p}/bound/times_len"))?;
        }
    }
    channels(&c)?;
    if let crate::Behavior::Code(code) = &c.behavior {
        self::code(code)?;
    }
    if let crate::Randomness::Seed(seed) = &c.randomness
        && !matches!(c.props.get(seed), Some(Param::Int(_)))
    {
        return Err(bad("randomness/seed", "a seed is an int parameter"));
    }
    Ok(c)
}

/// A schema: enum symbols' own parameters do not shadow their neighbours, list references
/// point at lists.
fn params(
    schema: &BTreeMap<Id, Param>,
    path: &str,
    outer: Option<&BTreeMap<Id, Param>>,
) -> Result<(), Issue> {
    for (name, param) in schema {
        let p = format!("{path}/{name}");
        if outer.is_some_and(|o| o.contains_key(name)) {
            return Err(bad(p, "shadows a parameter beside the enum"));
        }
        self::param(schema, param, &p)?;
        if let Param::Enum(variants) = param {
            if variants.is_empty() {
                return Err(bad(p, "an enum needs at least one symbol"));
            }
            for (symbol, variant) in variants {
                params(
                    &variant.props,
                    &format!("{p}/enum/{symbol}/props"),
                    Some(schema),
                )?;
            }
        }
    }
    Ok(())
}

fn param(siblings: &BTreeMap<Id, Param>, param: &Param, path: &str) -> Result<(), Issue> {
    let ordered = |min: Option<i64>, max: Option<i64>| match (min, max) {
        (Some(lo), Some(hi)) if lo > hi => Err(bad(path, "min above max")),
        _ => Ok(()),
    };
    match param {
        Param::Int(r) | Param::Px(r) | Param::Milli(r) | Param::Mdeg(r) => ordered(r.min, r.max),
        Param::Time(r) => ordered(r.min_ms, r.max_ms),
        Param::Token(k) if k.kinds.is_empty() => Err(bad(path, "no token kind")),
        Param::Asset(k) if k.kinds.is_empty() => Err(bad(path, "no asset kind")),
        Param::List(list) => {
            ordered(list.min_len, list.max_len)?;
            if matches!(list.items, Param::Enum(_) | Param::List(_)) {
                return Err(bad(path, "list items are scalars or references"));
            }
            if let Some(other) = &list.same_len_as
                && !matches!(siblings.get(other), Some(Param::List(_)))
            {
                return Err(bad(format!("{path}/same_len_as"), "not a list parameter"));
            }
            self::param(siblings, &list.items, &format!("{path}/items"))
        }
        _ => Ok(()),
    }
}

fn slot(c: &Contract, name: &Id, slot: &Slot) -> Result<(), Issue> {
    let p = format!("slots/{name}");
    if matches!(name.as_str(), "start" | "end") {
        return Err(bad(p, "`start` and `end` are the node's own anchors"));
    }
    if slot.roles.is_empty() {
        return Err(bad(format!("{p}/roles"), "at least one role"));
    }
    params(&slot.props, &format!("{p}/props"), None)?;
    if let Some(repeat) = &slot.repeat {
        list_param(c, &repeat.times.len_of, &format!("{p}/repeat/times/len_of"))?;
    }
    Ok(())
}

fn reading(c: &Contract) -> Result<(), Issue> {
    let reads = c
        .text_roles
        .iter()
        .any(|r| *r != atelier_doc::TextRole::NoText);
    match &c.reading {
        Reading::None if reads => Err(bad("reading", "text to read needs a window")),
        Reading::None => Ok(()),
        _ if c.text_roles.contains(&atelier_doc::TextRole::NoText) => Err(bad(
            "text_roles",
            "a primitive with text to read cannot take `none`",
        )),
        Reading::Span(span) => {
            if !matches!(c.props.get(&span.text), Some(Param::Text(_))) {
                return Err(bad("reading/span/text", "not a text parameter"));
            }
            if span.from.is_empty() || span.to.is_empty() {
                return Err(bad("reading/span", "at least one anchor at each end"));
            }
            for (end, points) in [("from", &span.from), ("to", &span.to)] {
                for point in points {
                    point_ok(c, point, &format!("reading/span/{end}"))?;
                }
            }
            // The last candidate must always exist, or the window would vanish.
            for points in [&span.from, &span.to] {
                if points.last().and_then(Point::slot).is_some() {
                    return Err(bad(
                        "reading/span",
                        "the last candidate is `start` or `end`",
                    ));
                }
            }
            Ok(())
        }
        Reading::Each(each) => {
            match c.props.get(&each.list) {
                Some(Param::List(l)) if matches!(l.items, Param::Text(_)) => {}
                _ => return Err(bad("reading/each/list", "not a list of text")),
            }
            if !matches!(c.props.get(&each.every), Some(Param::Time(_))) {
                return Err(bad("reading/each/every", "not a time parameter"));
            }
            Ok(())
        }
    }
}

/// A code-backed primitive: modules in the language of their kind, at most one logic module,
/// paths inside the primitive's folder.
fn code(code: &crate::Code) -> Result<(), Issue> {
    use crate::{Language, ModuleKind};
    if code.modules.is_empty() {
        return Err(bad("behavior/code/modules", "at least one module"));
    }
    let mut logic = 0;
    for (i, m) in code.modules.iter().enumerate() {
        let p = format!("behavior/code/modules/{i}");
        match (m.kind, m.language) {
            (ModuleKind::Logic, Language::Typescript) => logic += 1,
            (ModuleKind::Shader, Language::Wgsl) => {}
            _ => return Err(bad(p, "logic is TypeScript, a shader is WGSL")),
        }
        inside(&m.path, &format!("{p}/path"))?;
        match (m.language, &m.compiled) {
            (Language::Typescript, Some(js)) => {
                if extension(&m.path) != Some("ts") || extension(&js.path) != Some("js") {
                    return Err(bad(p, "TypeScript source is .ts, its compiled form .js"));
                }
                inside(&js.path, &format!("{p}/compiled/path"))?;
            }
            (Language::Typescript, None) => {
                return Err(bad(
                    format!("{p}/compiled"),
                    "TypeScript runs as its compiled JavaScript",
                ));
            }
            (Language::Wgsl, None) if extension(&m.path) == Some("wgsl") => {}
            (Language::Wgsl, None) => return Err(bad(format!("{p}/path"), "a .wgsl file")),
            (Language::Wgsl, Some(_)) => {
                return Err(bad(format!("{p}/compiled"), "a shader is not compiled"));
            }
        }
    }
    if logic > 1 {
        return Err(bad("behavior/code/modules", "at most one logic module"));
    }
    Ok(())
}

/// A property moves on one channel, wherever it is declared: `ambient`, a slot's `animates`
/// or an enum symbol's. Code-backed output is checked against this one map (ADR 0046).
fn channels(c: &Contract) -> Result<(), Issue> {
    let mut declared: Vec<(String, &Id, crate::Channel)> = c
        .ambient
        .iter()
        .map(|(n, &ch)| ("ambient".to_owned(), n, ch))
        .collect();
    for (slot_name, slot) in &c.slots {
        let at = format!("slots/{slot_name}");
        declared.extend(
            slot.animates
                .iter()
                .map(|(n, &ch)| (format!("{at}/animates"), n, ch)),
        );
        for (param, p) in &slot.props {
            if let Param::Enum(variants) = p {
                for (symbol, v) in variants {
                    let at = format!("{at}/props/{param}/enum/{symbol}/animates");
                    declared.extend(v.animates.iter().map(|(n, &ch)| (at.clone(), n, ch)));
                }
            }
        }
    }
    let mut seen: BTreeMap<&Id, crate::Channel> = BTreeMap::new();
    for (at, name, channel) in declared {
        match seen.insert(name, channel) {
            Some(other) if other != channel => {
                return Err(bad(
                    format!("{at}/{name}"),
                    format!("animated as {other:?} elsewhere"),
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

/// A file's extension, exactly as written: published files use lowercase ones.
fn extension(path: &str) -> Option<&str> {
    path.rsplit_once('.').map(|(_, e)| e)
}

/// A relative path inside the primitive's folder.
fn inside(path: &str, at: &str) -> Result<(), Issue> {
    let ok = !path.is_empty()
        && !path.starts_with('/')
        && path
            .split('/')
            .all(|seg| !seg.is_empty() && seg != "." && seg != "..");
    if ok {
        Ok(())
    } else {
        Err(bad(at, "a relative path inside the primitive's folder"))
    }
}

fn point_ok(c: &Contract, point: &Point, path: &str) -> Result<(), Issue> {
    if !point.is_valid() {
        return Err(bad(path, format!("`{}` is not an anchor", point.as_str())));
    }
    match point.slot() {
        Some(slot) if !c.slots.contains_key(slot) => Err(bad(path, format!("no slot `{slot}`"))),
        _ => Ok(()),
    }
}

fn list_param(c: &Contract, name: &Id, path: &str) -> Result<(), Issue> {
    match c.props.get(name) {
        Some(Param::List(_)) => Ok(()),
        _ => Err(bad(path, format!("`{name}` is not a list parameter"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_contract_reads_and_is_coherent() {
        for (id, bytes) in PRIMITIVES {
            if let Err(issue) = read_contract(id, bytes) {
                panic!("{id}: {issue:?}");
            }
        }
        // A successor is published, of the same primitive, a later version.
        for (id, c) in contracts() {
            if let Some(next) = &c.superseded_by {
                let (name, version) = id.split_once('@').unwrap();
                let (next_name, next_version) = next.as_str().split_once('@').unwrap();
                assert!(contract(next.as_str()).is_some(), "{id} → {next}");
                assert_eq!(name, next_name, "{id} → {next}");
                assert!(
                    next_version.parse::<u32>().unwrap() > version.parse::<u32>().unwrap(),
                    "{id} → {next}"
                );
            }
        }
        assert_eq!(contracts().count(), PRIMITIVES.len());
        assert!(contract("text@1").is_some());
        assert!(contract("text@3").is_none());
    }

    fn code_behavior(kind: &str, language: &str, path: &str, compiled: &str) -> String {
        format!(
            r#""behavior": {{ "code": {{ "modules": [{{ "kind": "{kind}", "language": "{language}", "path": "{path}", "hash": "{h}", "entry": "evaluate"{compiled} }}] }} }}"#,
            h = "0".repeat(64)
        )
    }

    fn compiled(path: &str) -> String {
        format!(
            r#", "compiled": {{ "path": "{path}", "hash": "{}" }}"#,
            "0".repeat(64)
        )
    }

    /// A code-backed primitive declares the same contract; only its behavior differs.
    #[test]
    fn a_code_backed_contract_reads() {
        let text = PRIMITIVES.iter().find(|p| p.0 == "text@1").unwrap().1;
        let behavior = format!(
            r#""behavior": {{ "code": {{ "modules": [{{ "kind": "logic", "language": "typescript", "path": "text/logic.ts", "hash": "{h}", "entry": "evaluate", "compiled": {{ "path": "text/logic.js", "hash": "{h}" }} }}, {{ "kind": "shader", "language": "wgsl", "path": "text/draw.wgsl", "hash": "{h}", "entry": "fragment" }}] }} }}"#,
            h = "0".repeat(64)
        );
        let code = text.replace(r#""behavior": "data""#, &behavior);
        assert_ne!(code, text);
        let c = read_contract("text@1", &code).unwrap();
        let crate::Behavior::Code(code) = &c.behavior else {
            panic!("code-backed");
        };
        assert_eq!(code.modules.len(), 2);
        assert_eq!(c.slots, contract("text@1").unwrap().slots);
    }

    #[test]
    fn incoherent_contracts_are_refused() {
        let text = PRIMITIVES.iter().find(|p| p.0 == "text@1").unwrap().1;
        let cases = [
            // The file names another primitive.
            ("text@3", text.to_owned()),
            // A window over a parameter that does not exist.
            (
                "text@1",
                text.replace(
                    r#""span": { "text": "text""#,
                    r#""span": { "text": "words""#,
                ),
            ),
            // A window that can vanish.
            (
                "text@1",
                text.replace(r#"["exit.start", "end"]"#, r#"["exit.start"]"#),
            ),
            // An anchor of a slot that does not exist.
            (
                "text@1",
                text.replace(r#"["enter.end", "start"]"#, r#"["intro.end", "start"]"#),
            ),
            // A keyframe on text.
            (
                "text@1",
                text.replace(r#""animatable": ["x", "y"]"#, r#""animatable": ["text"]"#),
            ),
            // A field the format does not have.
            ("text@1", text.replace(r#""stage""#, r#""status""#)),
            // A shader written in TypeScript.
            (
                "text@1",
                text.replace(
                    r#""behavior": "data""#,
                    &code_behavior("shader", "typescript", "text.ts", &compiled("text.js")),
                ),
            ),
            // A module outside the primitive's folder.
            (
                "text@1",
                text.replace(
                    r#""behavior": "data""#,
                    &code_behavior("logic", "typescript", "../x.ts", &compiled("x.js")),
                ),
            ),
            // Compiled JavaScript outside the primitive's folder.
            (
                "text@1",
                text.replace(
                    r#""behavior": "data""#,
                    &code_behavior("logic", "typescript", "x.ts", &compiled("../x.js")),
                ),
            ),
            // TypeScript without the JavaScript it runs as (ADR 0046).
            (
                "text@1",
                text.replace(
                    r#""behavior": "data""#,
                    &code_behavior("logic", "typescript", "x.ts", ""),
                ),
            ),
            // A compiled shader.
            (
                "text@1",
                text.replace(
                    r#""behavior": "data""#,
                    &code_behavior("shader", "wgsl", "x.wgsl", &compiled("x.js")),
                ),
            ),
            // Logic whose compiled form is not JavaScript.
            (
                "text@1",
                text.replace(
                    r#""behavior": "data""#,
                    &code_behavior("logic", "typescript", "x.ts", &compiled("x.ts")),
                ),
            ),
            // One property on two channels.
            (
                "text@1",
                text.replace(
                    r#""offset": "translate", "scale": "scale" }"#,
                    r#""offset": "scale", "scale": "scale" }"#,
                ),
            ),
            // A text primitive that may be `none`.
            (
                "text@1",
                text.replace(r#"["read", "texture"]"#, r#"["read", "none"]"#),
            ),
        ];
        for (id, bytes) in cases {
            assert!(
                id != "text@1" || bytes != text,
                "the case must change the file"
            );
            assert!(read_contract(id, &bytes).is_err(), "{id}: {bytes}");
        }
    }
}
