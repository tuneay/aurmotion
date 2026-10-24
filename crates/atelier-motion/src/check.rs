//! The contract check of the accept pipeline (`spec/02` §11, `spec/04` §4 step 4):
//! `unknown_primitive`, `unknown_slot`, `prop_schema`, `reading_window`.

use std::collections::BTreeMap;

use atelier_doc::time::{ticks, ticks_per_ms};
use atelier_doc::{
    Code, Document, Id, Issue, KeyframeValue, Layer, Node, PrimitiveContracts, PropValue, Tempo,
    TextRole,
};

use crate::contract::{Contract, Param, Reading};
use crate::registry::contract;

/// The hard reading time per Unicode scalar value: 50 ms, 20 characters a second
/// (`spec/03` §4, TYP-01).
pub const READING_MS_PER_CHAR: i64 = 50;

/// The published contracts as the accept pipeline's hook.
#[derive(Clone, Copy, Debug, Default)]
pub struct Contracts;

impl PrimitiveContracts for Contracts {
    fn check(&self, doc: &Document) -> Vec<Issue> {
        let tempo = match doc.nodes.get("film") {
            Some(Node::Film(film)) => film.tempo.as_ref(),
            _ => None,
        };
        let mut check = Check {
            doc,
            tempo,
            out: Vec::new(),
        };
        for (id, node) in &doc.nodes {
            if let Node::Layer(layer) = node {
                check.layer(id, layer);
            }
        }
        check.out
    }
}

struct Check<'a> {
    doc: &'a Document,
    tempo: Option<&'a Tempo>,
    out: Vec<Issue>,
}

impl Check<'_> {
    fn push(&mut self, code: Code, path: impl Into<String>, detail: impl Into<String>) {
        self.out.push(Issue::new(code, path, detail));
    }

    fn layer(&mut self, id: &Id, layer: &Layer) {
        let base = format!("nodes/{id}");
        let Some(c) = contract(layer.primitive.as_str()) else {
            self.push(
                Code::UnknownPrimitive,
                format!("{base}/use"),
                format!("no published primitive `{}`", layer.primitive),
            );
            return;
        };
        if !c.text_roles.contains(&layer.text_role) {
            self.push(
                Code::PropSchema,
                format!("{base}/text_role"),
                format!("`{}` allows {:?}", c.id, c.text_roles),
            );
        }
        self.params(&c.props, &layer.props, &format!("{base}/props"));
        for (name, motion) in &layer.motions {
            let mp = format!("{base}/motions/{name}");
            let Some(slot) = c.slots.get(name) else {
                self.push(
                    Code::UnknownSlot,
                    mp,
                    format!("`{}` has no slot `{name}`", c.id),
                );
                continue;
            };
            if !slot.roles.contains(&motion.role) {
                self.push(
                    Code::UnknownSlot,
                    format!("{mp}/role"),
                    format!("slot `{name}` allows {:?}", slot.roles),
                );
            }
            self.params(&slot.props, &motion.props, &format!("{mp}/props"));
        }
        for (name, keyframe) in &layer.keyframes {
            let kp = format!("{base}/keyframes/{name}");
            let property = &keyframe.property;
            let param = c
                .animatable
                .contains(property)
                .then(|| c.props.get(property))
                .flatten();
            let Some(param) = param else {
                self.push(
                    Code::PropSchema,
                    format!("{kp}/property"),
                    format!("`{property}` of `{}` is not animatable", c.id),
                );
                continue;
            };
            let value = match &keyframe.value {
                KeyframeValue::Px(n) => PropValue::Px(*n),
                KeyframeValue::Milli(n) => PropValue::Milli(*n),
                KeyframeValue::Mdeg(n) => PropValue::Mdeg(*n),
                KeyframeValue::Token(t) => PropValue::Token(t.clone()),
            };
            self.value(param, &value, &format!("{kp}/value"), &BTreeMap::new());
        }
        if layer.text_role == TextRole::Read {
            self.reading_window(c, &base, layer);
        }
    }

    /// The fixed windows of an `each` reading: every item readable in its window.
    fn reading_window(&mut self, c: &Contract, base: &str, layer: &Layer) {
        let Reading::Each(each) = &c.reading else {
            return;
        };
        let (Some(PropValue::List(items)), Some(PropValue::Time(every))) =
            (layer.props.get(&each.list), layer.props.get(&each.every))
        else {
            return;
        };
        // A beat time without a tempo is `tempo_missing`, reported by validation.
        let Some(window) = ticks(every, self.tempo) else {
            return;
        };
        let longest = items
            .iter()
            .filter_map(|item| match item {
                PropValue::Text(t) => Some(atelier_doc::text::scalar_count(t.as_str())),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        let hard = i128::from(READING_MS_PER_CHAR)
            * i128::try_from(longest).unwrap_or(i128::MAX / 4)
            * ticks_per_ms(self.tempo);
        if window < hard {
            self.push(
                Code::ReadingWindow,
                format!("{base}/props/{}", each.every),
                format!(
                    "the longest item has {longest} characters and needs {} ms",
                    i128::from(READING_MS_PER_CHAR) * i128::try_from(longest).unwrap_or(0)
                ),
            );
        }
    }

    /// A parameter map against a schema: every declared parameter present, nothing else, every
    /// value of its type. An enum's symbol adds the parameters it requires.
    fn params(
        &mut self,
        schema: &BTreeMap<Id, Param>,
        values: &BTreeMap<Id, PropValue>,
        path: &str,
    ) {
        let mut expected: BTreeMap<&Id, &Param> = schema.iter().collect();
        for (name, param) in schema {
            if let (Param::Enum(variants), Some(PropValue::Enum(symbol))) =
                (param, values.get(name))
                && let Some(variant) = variants.get(symbol)
            {
                expected.extend(variant.props.iter());
            }
        }
        for (&name, &param) in &expected {
            match values.get(name) {
                Some(value) => self.value(param, value, &format!("{path}/{name}"), values),
                None => self.push(
                    Code::PropSchema,
                    format!("{path}/{name}"),
                    format!("the primitive requires `{name}`"),
                ),
            }
        }
        for name in values.keys() {
            if !expected.contains_key(name) {
                self.push(
                    Code::PropSchema,
                    format!("{path}/{name}"),
                    format!("the primitive has no parameter `{name}` here"),
                );
            }
        }
    }

    fn range(&mut self, path: &str, n: i64, min: Option<i64>, max: Option<i64>) {
        if min.is_some_and(|lo| n < lo) || max.is_some_and(|hi| n > hi) {
            let lo = min.map_or(String::new(), |v| v.to_string());
            let hi = max.map_or(String::new(), |v| v.to_string());
            self.push(Code::PropSchema, path, format!("{n} is outside {lo}..{hi}"));
        }
    }

    fn value(
        &mut self,
        param: &Param,
        value: &PropValue,
        path: &str,
        siblings: &BTreeMap<Id, PropValue>,
    ) {
        match (param, value) {
            (Param::Text(_), PropValue::Text(_)) | (Param::Bool(_), PropValue::Bool(_)) => {}
            (Param::Int(r), PropValue::Int(n))
            | (Param::Px(r), PropValue::Px(n))
            | (Param::Milli(r), PropValue::Milli(n))
            | (Param::Mdeg(r), PropValue::Mdeg(n)) => self.range(path, *n, r.min, r.max),
            (Param::Enum(variants), PropValue::Enum(symbol)) => {
                if !variants.contains_key(symbol) {
                    let names: Vec<&str> = variants.keys().map(Id::as_str).collect();
                    self.push(
                        Code::PropSchema,
                        path,
                        format!("`{symbol}` is not one of {names:?}"),
                    );
                }
            }
            (Param::Time(r), PropValue::Time(t)) => {
                if let Some(t) = ticks(t, self.tempo) {
                    let per = ticks_per_ms(self.tempo);
                    let low = r.min_ms.is_some_and(|lo| t < i128::from(lo) * per);
                    let high = r.max_ms.is_some_and(|hi| t > i128::from(hi) * per);
                    if low || high {
                        self.push(
                            Code::PropSchema,
                            path,
                            format!("outside {:?}..{:?} ms", r.min_ms, r.max_ms),
                        );
                    }
                }
            }
            (Param::Token(k), PropValue::Token(id)) => {
                // A missing token is `dangling_reference`, reported by validation.
                if let Some(token) = self.doc.tokens.get(id) {
                    let kind = crate::TokenKind::of(token);
                    if !k.kinds.contains(&kind) {
                        self.push(
                            Code::PropSchema,
                            path,
                            format!("`{id}` is a {kind:?} token; {:?} allowed", k.kinds),
                        );
                    }
                }
            }
            (Param::Asset(k), PropValue::Asset(id)) => {
                if let Some(asset) = self.doc.assets.get(id)
                    && !k.kinds.contains(&asset.kind)
                {
                    self.push(
                        Code::PropSchema,
                        path,
                        format!("`{id}` is a {:?} asset; {:?} allowed", asset.kind, k.kinds),
                    );
                }
            }
            (Param::Node(n), PropValue::Node(id)) => match self.doc.nodes.get(id) {
                Some(Node::Layer(layer)) => {
                    if let Some(uses) = &n.uses
                        && !uses.contains(&layer.primitive)
                    {
                        self.push(
                            Code::PropSchema,
                            path,
                            format!("`{id}` uses `{}`; {uses:?} allowed", layer.primitive),
                        );
                    }
                }
                Some(_) => self.push(Code::PropSchema, path, format!("`{id}` is not a layer")),
                None => {}
            },
            (Param::List(l), PropValue::List(items)) => {
                let len = i64::try_from(items.len()).unwrap_or(i64::MAX);
                if l.min_len.is_some_and(|lo| len < lo) || l.max_len.is_some_and(|hi| len > hi) {
                    self.push(
                        Code::PropSchema,
                        path,
                        format!("{len} items; {:?}..{:?} allowed", l.min_len, l.max_len),
                    );
                }
                if let Some(other) = &l.same_len_as
                    && let Some(PropValue::List(them)) = siblings.get(other)
                    && them.len() != items.len()
                {
                    self.push(
                        Code::PropSchema,
                        path,
                        format!("{len} items; `{other}` has {}", them.len()),
                    );
                }
                for (i, item) in items.iter().enumerate() {
                    self.value(&l.items, item, &format!("{path}/list/{i}"), siblings);
                }
            }
            (param, value) => self.push(
                Code::PropSchema,
                path,
                format!("expected {}, found {}", param.name(), kind_of(value)),
            ),
        }
    }
}

fn kind_of(value: &PropValue) -> &'static str {
    match value {
        PropValue::Text(_) => "text",
        PropValue::Int(_) => "int",
        PropValue::Bool(_) => "bool",
        PropValue::Enum(_) => "enum",
        PropValue::Px(_) => "px",
        PropValue::Milli(_) => "milli",
        PropValue::Mdeg(_) => "mdeg",
        PropValue::Time(_) => "time",
        PropValue::Token(_) => "token",
        PropValue::Asset(_) => "asset",
        PropValue::Node(_) => "node",
        PropValue::List(_) => "list",
    }
}
