//! The `QuickJS` sandbox (ADR 0045). Every call gets a fresh runtime and context, so no state
//! survives from one frame to the next and a frame's result cannot depend on the order frames
//! are evaluated in.
//!
//! What the context has: the base objects, `eval`, JSON, `RegExp`, Map and Set, typed arrays and
//! Promise (module evaluation returns one). What it lacks: `Date`, `performance`, `WeakRef` and
//! `FinalizationRegistry` (they would make the clock or the collector observable), a module
//! loader, and every host binding. Capability names a module might reach for are poisoned:
//! touching one records a violation on the host side, so catching the exception does not help.
//!
//! Limits are deterministic: fuel counts the engine's interrupt polls, not wall time, and
//! memory is the runtime's own allocation count. The same module and input hit the same limit
//! at the same point every time on one backend. One exception, for liveness only: native work
//! between two polls (a builtin over a large array, the collector near the memory limit) is
//! invisible to fuel, so a wall-clock backstop far above the fuel's cost stops it (ADR 0045).
//! It can refuse a module; it never changes a result.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use rquickjs::context::intrinsic;
use rquickjs::module::Evaluated;
use rquickjs::promise::PromiseState;
use rquickjs::{Context, Ctx, Error, Exception, Function, Module, Runtime, Value};

use crate::{CodeCode, CodeError, Limits};

/// Names that would reach outside the sandbox, by what they reach for.
const POISONED: &[(CodeCode, &[&str])] = &[
    (
        CodeCode::Clock,
        &[
            "Date",
            "performance",
            "setTimeout",
            "setInterval",
            "setImmediate",
            "clearTimeout",
            "clearInterval",
            "requestAnimationFrame",
            "queueMicrotask",
            // Atomics.wait blocks on wall time; shared memory exists only for it.
            "Atomics",
            "SharedArrayBuffer",
        ],
    ),
    (
        CodeCode::File,
        &[
            "require",
            "process",
            "module",
            "exports",
            "Deno",
            "Bun",
            "std",
            "os",
            "scriptArgs",
            "print",
        ],
    ),
    (
        CodeCode::Network,
        &[
            "fetch",
            "XMLHttpRequest",
            "WebSocket",
            "EventSource",
            "navigator",
            "Request",
            "Response",
            "Headers",
        ],
    ),
];

/// Installs the poisoned names and the seeded `Math.random`; frozen so the module cannot
/// undo it.
const BOOTSTRAP: &str = r"
(deny, random, poisoned) => {
  for (const [kind, ...names] of poisoned) {
    for (const name of names) {
      Object.defineProperty(globalThis, name, {
        get() { return deny(kind, name); },
        set() { return deny(kind, name); },
        configurable: false,
      });
    }
  }
  Object.defineProperty(Math, 'random', { value: random, writable: false, configurable: false });
}
";

/// The seeded generator behind `Math.random`: `SplitMix64`, started from the seed's BLAKE3 in
/// its own domain (`spec/05` §2). Every call of the module restarts it, so the sequence
/// depends on the seed alone; a module that wants per-frame noise mixes in the frame itself.
pub const RANDOM_CONTEXT: &str = "atelier 2026-10-24 code primitive random v1";

struct SplitMix(u64);

impl SplitMix {
    fn from_seed(seed: i64) -> SplitMix {
        let hash = blake3::derive_key(RANDOM_CONTEXT, &seed.to_le_bytes());
        let mut first = [0u8; 8];
        first.copy_from_slice(&hash[..8]);
        SplitMix(u64::from_le_bytes(first))
    }

    /// A double in [0, 1) from the top 53 bits: exact in IEEE arithmetic.
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        #[expect(
            clippy::cast_precision_loss,
            reason = "a 53-bit integer is exact in f64"
        )]
        let mantissa = (z >> 11) as f64;
        mantissa * (1.0 / 9_007_199_254_740_992.0)
    }
}

/// What stopped a run.
#[derive(Clone, Copy)]
enum Stop {
    /// The deterministic budget.
    Fuel,
    /// The wall-clock backstop.
    Backstop,
}

/// Runs `entry` of the JavaScript module `source` on the JSON text `input`; returns the JSON
/// text of its result.
pub(crate) fn run(
    source: &[u8],
    entry: &str,
    input: &str,
    seed: Option<i64>,
    limits: Limits,
) -> Result<String, CodeError> {
    session(source, seed, limits, |ctx, module| {
        let function = function(module, entry)?;
        let argument = ctx.json_parse(input).map_err(|e| Fault::caught(ctx, e))?;
        let value: Value<'_> = function
            .call((argument,))
            .map_err(|e| Fault::caught(ctx, e))?;
        if value.as_promise().is_some() {
            return Err(Fault::Coded(CodeError::new(
                CodeCode::Async,
                "the entry returned a promise; evaluation is synchronous",
            )));
        }
        let text = ctx
            .json_stringify(value)
            .map_err(|e| Fault::caught(ctx, e))?
            .ok_or_else(|| {
                Fault::Coded(CodeError::new(
                    CodeCode::BadOutput,
                    "the entry returned nothing JSON can carry",
                ))
            })?;
        text.to_string().map_err(|e| Fault::caught(ctx, e))
    })
}

/// Loads the module and checks that it exports `entry` as a function, without calling it.
pub(crate) fn declares(source: &[u8], entry: &str, limits: Limits) -> Result<(), CodeError> {
    session(source, None, limits, |_, module| {
        function(module, entry).map(|_| String::new())
    })
    .map(|_| ())
}

fn function<'js>(module: &Module<'js, Evaluated>, entry: &str) -> Result<Function<'js>, Fault> {
    module.get(entry).map_err(|_| {
        Fault::Coded(CodeError::new(
            CodeCode::Entry,
            format!("the module exports no function `{entry}`"),
        ))
    })
}

/// A fresh runtime and context with the sandbox installed and `source` evaluated as a module;
/// `body` runs inside. Violations the host recorded and spent fuel outrank `body`'s result.
fn session(
    source: &[u8],
    seed: Option<i64>,
    limits: Limits,
    body: impl for<'js> FnOnce(&Ctx<'js>, &Module<'js, Evaluated>) -> Result<String, Fault>,
) -> Result<String, CodeError> {
    let failed = |e: Error| CodeError::new(CodeCode::Exception, format!("the engine: {e}"));
    let runtime = Runtime::new().map_err(failed)?;
    runtime.set_memory_limit(limits.memory_bytes);
    runtime.set_max_stack_size(limits.stack_bytes);
    let stopped = Rc::new(Cell::new(None::<Stop>));
    {
        let stopped = stopped.clone();
        let mut polls = 0u64;
        let started = Instant::now();
        let backstop = Duration::from_millis(limits.backstop_ms);
        runtime.set_interrupt_handler(Some(Box::new(move || {
            polls += 1;
            if stopped.get().is_none() {
                if polls > limits.fuel_polls {
                    stopped.set(Some(Stop::Fuel));
                } else if started.elapsed() > backstop {
                    stopped.set(Some(Stop::Backstop));
                }
            }
            stopped.get().is_some()
        })));
    }
    let context = Context::custom::<(
        intrinsic::Eval,
        intrinsic::RegExpCompiler,
        intrinsic::RegExp,
        intrinsic::Json,
        intrinsic::MapSet,
        intrinsic::TypedArrays,
        intrinsic::Promise,
    )>(&runtime)
    .map_err(failed)?;
    let violation: Rc<RefCell<Option<CodeError>>> = Rc::new(RefCell::new(None));

    let result = context.with(|ctx| -> Result<String, Fault> {
        install(&ctx, &violation, seed)?;
        let module = Module::declare(ctx.clone(), "logic.js", source).map_err(|e| {
            match Fault::caught(&ctx, e) {
                Fault::Thrown(message) if message.contains("could not load module") => {
                    Fault::Coded(CodeError::new(CodeCode::Import, message))
                }
                Fault::Thrown(message) if message.starts_with("SyntaxError") => {
                    Fault::Coded(CodeError::new(CodeCode::Syntax, message))
                }
                other => other,
            }
        })?;
        let (module, promise) = module.eval().map_err(|e| Fault::caught(&ctx, e))?;
        match promise.state() {
            PromiseState::Resolved => {}
            PromiseState::Rejected => {
                return Err(match promise.result::<Value<'_>>() {
                    Some(Err(e)) => Fault::caught(&ctx, e),
                    _ => Fault::Thrown("the module's top level failed".into()),
                });
            }
            PromiseState::Pending => {
                return Err(Fault::Coded(CodeError::new(
                    CodeCode::Async,
                    "the module's top level awaits",
                )));
            }
        }
        body(&ctx, &module)
    });

    // What the host saw outranks what the module made of it.
    if let Some(v) = violation.borrow_mut().take() {
        return Err(v);
    }
    match stopped.get() {
        Some(Stop::Fuel) => {
            return Err(CodeError::new(
                CodeCode::TimeLimit,
                format!("past {} interrupt polls", limits.fuel_polls),
            ));
        }
        Some(Stop::Backstop) => {
            return Err(CodeError::new(
                CodeCode::TimeLimit,
                format!(
                    "past the {} ms backstop: native work the fuel does not see",
                    limits.backstop_ms
                ),
            ));
        }
        None => {}
    }
    let text = result.map_err(Fault::coded)?;
    if runtime.is_job_pending() {
        return Err(CodeError::new(
            CodeCode::Async,
            "the module left a promise job or a dynamic import behind",
        ));
    }
    Ok(text)
}

/// Installs the poisoned names and `Math.random`.
fn install<'js>(
    ctx: &Ctx<'js>,
    violation: &Rc<RefCell<Option<CodeError>>>,
    seed: Option<i64>,
) -> Result<(), Fault> {
    let caught = |e| Fault::caught(ctx, e);
    let record = violation.clone();
    let deny = Function::new(
        ctx.clone(),
        move |ctx: Ctx<'js>, kind: String, name: String| -> rquickjs::Result<()> {
            let code = POISONED
                .iter()
                .map(|(code, _)| *code)
                .find(|c| c.as_str() == kind)
                .unwrap_or(CodeCode::File);
            let mut slot = record.borrow_mut();
            if slot.is_none() {
                *slot = Some(CodeError::new(
                    code,
                    format!("`{name}` is outside the sandbox"),
                ));
            }
            Err(Exception::throw_message(
                &ctx,
                &format!("{name} is outside the sandbox"),
            ))
        },
    )
    .map_err(caught)?;
    let record = violation.clone();
    let generator = RefCell::new(seed.map(SplitMix::from_seed));
    let random = Function::new(ctx.clone(), move |ctx: Ctx<'js>| -> rquickjs::Result<f64> {
        if let Some(g) = generator.borrow_mut().as_mut() {
            return Ok(g.next());
        }
        let mut slot = record.borrow_mut();
        if slot.is_none() {
            *slot = Some(CodeError::new(
                CodeCode::Random,
                "Math.random in a primitive whose contract declares no seed",
            ));
        }
        Err(Exception::throw_message(
            &ctx,
            "Math.random needs the contract's seed",
        ))
    })
    .map_err(caught)?;
    let poisoned: Vec<Vec<&str>> = POISONED
        .iter()
        .map(|(code, names)| {
            std::iter::once(code.as_str())
                .chain(names.iter().copied())
                .collect()
        })
        .collect();
    let bootstrap: Function<'js> = ctx.eval(BOOTSTRAP).map_err(caught)?;
    bootstrap
        .call::<_, ()>((deny, random, poisoned))
        .map_err(caught)
}

/// How a run failed before its output was read.
enum Fault {
    /// Already coded.
    Coded(CodeError),
    /// The module threw this: `Name: message`.
    Thrown(String),
}

impl Fault {
    /// The pending exception after `error`.
    fn caught(ctx: &Ctx<'_>, error: Error) -> Fault {
        match error {
            Error::Exception => Fault::Thrown(describe(&ctx.catch())),
            other => Fault::Thrown(other.to_string()),
        }
    }

    /// The exception's code: the engine's own limits by their messages, else the module's.
    fn coded(self) -> CodeError {
        match self {
            Fault::Coded(e) => e,
            // Concatenation builds ropes, so a doubling string meets the engine's length
            // limit (2^30) before the memory limit: a size limit all the same.
            Fault::Thrown(m) if m.contains("out of memory") || m.contains("string too long") => {
                CodeError::new(CodeCode::MemoryLimit, m)
            }
            Fault::Thrown(m) if m.contains("Maximum call stack size exceeded") => {
                CodeError::new(CodeCode::StackLimit, m)
            }
            Fault::Thrown(m) => CodeError::new(CodeCode::Exception, m),
        }
    }
}

/// `Name: message`, or the value as text.
fn describe(value: &Value<'_>) -> String {
    if let Some(e) = value.as_exception() {
        let name: Option<String> = e.get("name").ok();
        return format!(
            "{}: {}",
            name.unwrap_or_else(|| "Error".into()),
            e.message().unwrap_or_default()
        );
    }
    if let Some(s) = value.as_string().and_then(|s| s.to_string().ok()) {
        return s;
    }
    format!("{value:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_generator_is_seeded_and_in_range() {
        let mut a = SplitMix::from_seed(7);
        let mut b = SplitMix::from_seed(7);
        let mut c = SplitMix::from_seed(8);
        let xs: Vec<f64> = (0..1000).map(|_| a.next()).collect();
        let ys: Vec<f64> = (0..1000).map(|_| b.next()).collect();
        assert_eq!(xs, ys);
        assert_ne!(xs[0], c.next());
        assert!(xs.iter().all(|x| (0.0..1.0).contains(x)));
    }
}
