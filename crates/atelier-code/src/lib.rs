//! Sandboxed runtime for code-backed primitives (P5, ADR 0029): TypeScript logic run as its
//! compiled JavaScript in `QuickJS`, and WGSL validated with naga.
//!
//! - **One contract.** A code-backed primitive declares the same contract as a data one; only
//!   `behavior` differs (ADR 0028 §4). Its logic module turns a [`LogicInput`] into values for
//!   the properties the contract declares, each in its channel's form (ADR 0046).
//! - **Pinned bytes.** The runtime runs only bytes whose BLAKE3 matches the contract; changed
//!   code is a new primitive version.
//! - **Sandbox** (ADR 0045): a fresh `QuickJS` runtime per call; no clock, no files, no network,
//!   no module loader; `Math.random` only from the contract's seed; deterministic fuel, memory
//!   and stack limits. Every violation is a coded rejection ([`CodeCode`]); the engine never
//!   crashes on a module.
//! - **WGSL** (ADR 0047): validated here, against the shader node's ABI too ([`shader`],
//!   ADR 0071); the render graph's shader node runs it.
//!
//! Architecture: `docs/cekirdek-mimari.md` §4 ("Primitive çalışma zamanı").

mod api;
mod error;
mod sandbox;
mod schema;
pub mod shader;
mod wgsl;

use std::collections::BTreeMap;

use atelier_doc::Id;
use atelier_motion::{Behavior, Channel, Code, Contract, Language, Module, ModuleKind, Param};

pub use api::{
    ChannelValue, Drawing, FillRule, LogicInput, LogicOutput, Path, Prop, Resolved, Seg, SlotState,
};
pub use error::{CodeCode, CodeError};
pub use sandbox::RANDOM_CONTEXT;
pub use schema::json_schema;
pub use wgsl::validate_wgsl;

/// The JavaScript engine, as render records name it: it decides a code-backed layer's values.
pub const ENGINE: &str = "QuickJS-ng 0.16.2 (rquickjs 0.14.0)";

/// The rquickjs version the workspace pins; `Cargo.toml` and this must agree (a test checks).
pub const RQUICKJS_VERSION: &str = "0.14.0";

/// A logic module's limits for one call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Fuel: how many times the engine may poll for an interrupt. `QuickJS` polls once every
    /// 10 000 backward jumps and calls; the count is the same on every run.
    pub fuel_polls: u64,
    /// The runtime's allocations, in bytes.
    pub memory_bytes: usize,
    /// The native stack the interpreter may use, in bytes.
    pub stack_bytes: usize,
    /// The wall-clock backstop, checked at each poll: for native work fuel does not see. It
    /// is far above the fuel's cost, so interpreted code always meets the fuel first.
    pub backstop_ms: u64,
}

/// The limits every logic module runs under (ADR 0045, measured there).
pub const LIMITS: Limits = Limits {
    fuel_polls: 1_000,
    memory_bytes: 16 << 20,
    stack_bytes: 256 << 10,
    backstop_ms: 2_000,
};

/// The most path segments one drawing may carry: the vector node's work stays bounded.
pub const MAX_SEGMENTS: usize = 65_536;

/// Evaluates a code-backed primitive's logic at one frame under [`LIMITS`].
///
/// # Errors
///
/// A module whose bytes are missing or changed, any sandbox violation, or an output that
/// breaks the contract.
pub fn evaluate(contract: &Contract, input: &LogicInput) -> Result<Resolved, CodeError> {
    let (module, js) = logic(contract)?;
    let output = run(js, module.entry.as_str(), input, LIMITS)?;
    resolve(contract, &output)
}

/// A shader-only primitive's module (ADR 0071): its pinned WGSL, checked against the shader
/// node's ABI, and its entry; `None` when the primitive has a logic module.
///
/// # Errors
///
/// A data primitive, a module whose bytes are missing or changed, or a module the ABI refuses.
pub fn shader_module(contract: &Contract) -> Result<Option<(&'static str, &str)>, CodeError> {
    let code = code(contract)?;
    if code.modules.iter().any(|m| m.kind == ModuleKind::Logic) {
        return Ok(None);
    }
    let module = code
        .modules
        .iter()
        .find(|m| m.kind == ModuleKind::Shader)
        .ok_or_else(|| CodeError::new(CodeCode::Entry, "no module"))?;
    let bytes = pinned(contract, &module.path, module.hash.as_str())?;
    shader::check_shader(bytes, module.entry.as_str())?;
    let source = std::str::from_utf8(bytes)
        .map_err(|e| CodeError::new(CodeCode::Shader, format!("not UTF-8: {e}")))?;
    Ok(Some((source, module.entry.as_str())))
}

/// Runs a logic module's JavaScript on `input`, without pinning: for code that is not yet a
/// primitive (candidates, tests). The sandbox and the limits are the same.
///
/// # Errors
///
/// Any sandbox violation, or an output that is not the logic API's shape.
pub fn run(
    js: &[u8],
    entry: &str,
    input: &LogicInput,
    limits: Limits,
) -> Result<LogicOutput, CodeError> {
    let text = serde_json::to_string(input)
        .map_err(|e| CodeError::new(CodeCode::BadOutput, format!("the input: {e}")))?;
    let out = sandbox::run(js, entry, &text, input.seed, limits)?;
    let raw: BTreeMap<String, ChannelValue> = serde_json::from_str(&out)
        .map_err(|e| CodeError::new(CodeCode::BadOutput, format!("{e}: {out:.200}")))?;
    raw.into_iter()
        .map(|(name, value)| {
            let id = Id::new(&name).map_err(|_| {
                CodeError::new(
                    CodeCode::UndeclaredProperty,
                    format!("`{name}` is not an id"),
                )
            })?;
            Ok((id, value))
        })
        .collect()
}

/// Runs `entry` of a JavaScript module on the JSON text `input` and returns the entry's result
/// as JSON text: the same sandbox as [`run`], unseeded, without the logic API's shapes. The
/// brain's film script host uses it (ADR 0051 §2, ADR 0074): the SDK and a script bundled into
/// one module, the script's batch and source map out.
///
/// # Errors
///
/// Any sandbox violation, an exception, or a result JSON cannot carry.
pub fn run_json(js: &[u8], entry: &str, input: &str, limits: Limits) -> Result<String, CodeError> {
    sandbox::run(js, entry, input, None, limits)
}

/// Applies a logic output's values through their channels: opacity and scale multiply,
/// translate adds, content is the layer's drawing.
///
/// # Errors
///
/// A property the contract does not declare, a value of the wrong form or out of range, or
/// a channel without an evaluation meaning yet.
pub fn resolve(contract: &Contract, output: &LogicOutput) -> Result<Resolved, CodeError> {
    let declared = declared(contract);
    let mut layer = Resolved {
        opacity: 1.0,
        translate: [0.0, 0.0],
        scale: 1.0,
        drawing: None,
    };
    let range =
        |name: &Id, what: &str| CodeError::new(CodeCode::OutputRange, format!("`{name}`: {what}"));
    let form = |name: &Id, channel: Channel| {
        CodeError::new(
            CodeCode::BadOutput,
            format!("`{name}` is not the form the {channel:?} channel takes"),
        )
    };
    for (name, value) in output {
        let channel = *declared.get(name).ok_or_else(|| {
            CodeError::new(
                CodeCode::UndeclaredProperty,
                format!("the contract declares no property `{name}`"),
            )
        })?;
        match (channel, value) {
            (Channel::Opacity, ChannelValue::Number(a)) => {
                if !(0.0..=1.0).contains(a) {
                    return Err(range(name, "opacity is 0–1"));
                }
                layer.opacity *= a;
            }
            (Channel::Scale, ChannelValue::Number(s)) => {
                if !s.is_finite() || *s < 0.0 {
                    return Err(range(name, "scale is finite and not negative"));
                }
                layer.scale *= s;
            }
            (Channel::Translate, ChannelValue::Pair([x, y])) => {
                if !x.is_finite() || !y.is_finite() {
                    return Err(range(name, "translate is finite"));
                }
                layer.translate = [layer.translate[0] + x, layer.translate[1] + y];
            }
            (Channel::Content, ChannelValue::Drawing(d)) => {
                if layer.drawing.is_some() {
                    return Err(CodeError::new(
                        CodeCode::BadOutput,
                        "one drawing per layer: its single ink is one composite",
                    ));
                }
                if !matches!(contract.props.get(&d.ink), Some(Param::Token(k)) if k.kinds == [atelier_motion::TokenKind::Color])
                {
                    return Err(CodeError::new(
                        CodeCode::BadOutput,
                        format!("ink `{}` is not a color-token parameter", d.ink),
                    ));
                }
                let segments: usize = d.paths.iter().map(|p| p.segs.len()).sum();
                if segments > MAX_SEGMENTS {
                    return Err(range(name, "more than 65 536 path segments"));
                }
                if !d.paths.iter().flat_map(|p| &p.segs).all(finite) {
                    return Err(range(name, "path points are finite"));
                }
                layer.drawing = Some(d.clone());
            }
            (Channel::Opacity | Channel::Scale | Channel::Translate | Channel::Content, _) => {
                return Err(form(name, channel));
            }
            (other, _) => {
                return Err(CodeError::new(
                    CodeCode::UnsupportedChannel,
                    format!("`{name}` ({other:?}) has no evaluation meaning yet"),
                ));
            }
        }
    }
    Ok(layer)
}

fn finite(seg: &Seg) -> bool {
    let points: &[[f64; 2]] = match seg {
        Seg::Move(p) | Seg::Line(p) => std::slice::from_ref(p),
        Seg::Quad(ps) => ps,
        Seg::Cubic(ps) => ps,
        Seg::Close => &[],
    };
    points.iter().flatten().all(|v| v.is_finite())
}

/// Every property the contract lets the code move, with its channel: `ambient`, each slot's
/// `animates` and its enum symbols'. The registry guarantees one channel per name.
fn declared(contract: &Contract) -> BTreeMap<Id, Channel> {
    let mut out: BTreeMap<Id, Channel> = contract.ambient.clone();
    for slot in contract.slots.values() {
        out.extend(slot.animates.iter().map(|(p, &c)| (p.clone(), c)));
        for param in slot.props.values() {
            if let Param::Enum(variants) = param {
                for v in variants.values() {
                    out.extend(v.animates.iter().map(|(p, &c)| (p.clone(), c)));
                }
            }
        }
    }
    out
}

/// The code of a code-backed contract.
fn code(contract: &Contract) -> Result<&Code, CodeError> {
    match &contract.behavior {
        Behavior::Code(code) => Ok(code),
        Behavior::Data => Err(CodeError::new(
            CodeCode::Entry,
            format!("{} is a data primitive", contract.id.as_str()),
        )),
    }
}

/// The logic module and its pinned JavaScript.
fn logic(contract: &Contract) -> Result<(&Module, &'static [u8]), CodeError> {
    let module = code(contract)?
        .modules
        .iter()
        .find(|m| m.kind == ModuleKind::Logic)
        .ok_or_else(|| {
            CodeError::new(
                CodeCode::Entry,
                format!(
                    "{} has no logic module; a shader-only primitive draws in the shader node (ADR 0071)",
                    contract.id.as_str()
                ),
            )
        })?;
    let compiled = module.compiled.as_ref().ok_or_else(|| {
        CodeError::new(
            CodeCode::ModuleHash,
            "the logic module has no compiled form",
        )
    })?;
    let js = pinned(contract, &compiled.path, compiled.hash.as_str())?;
    Ok((module, js))
}

/// A module file's bytes, if they match `hash`.
fn pinned(contract: &Contract, path: &str, hash: &str) -> Result<&'static [u8], CodeError> {
    let id = contract.id.as_str();
    let bytes = atelier_motion::module_file(id, path)
        .ok_or_else(|| CodeError::new(CodeCode::ModuleHash, format!("{id}: no file {path}")))?;
    let actual = blake3::hash(bytes).to_hex();
    if actual.as_str() == hash {
        Ok(bytes)
    } else {
        Err(CodeError::new(
            CodeCode::ModuleHash,
            format!(
                "{id}: {path} hashes to {actual}, the contract pins {hash}; changed code is a new version"
            ),
        ))
    }
}

/// Checks a code-backed contract's modules as the contract check does: every file present and
/// matching its hash, the JavaScript declaring its entry, every WGSL module valid.
///
/// # Errors
///
/// The first module that fails.
pub fn verify(contract: &Contract) -> Result<(), CodeError> {
    for module in &code(contract)?.modules {
        let source = pinned(contract, &module.path, module.hash.as_str())?;
        match module.language {
            Language::Wgsl => shader::check_shader(source, module.entry.as_str())?,
            Language::Typescript => {
                let (_, js) = logic(contract)?;
                sandbox::declares(js, module.entry.as_str(), LIMITS)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_versions_match_the_workspace() {
        let manifest = include_str!("../../../Cargo.toml");
        assert!(manifest.contains(&format!("rquickjs = {{ version = \"={RQUICKJS_VERSION}\"")));
        assert!(ENGINE.contains(RQUICKJS_VERSION));
    }
}
