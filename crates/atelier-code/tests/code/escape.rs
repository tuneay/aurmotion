//! Every way out of the sandbox is a coded rejection; catching the exception does not help.

use atelier_code::{CodeCode, LIMITS, Limits, run};

use crate::{eval, input, refused};

fn body(code: &str) -> String {
    format!("export function evaluate(input) {{ {code}; return {{}}; }}")
}

/// The same attempt, bare and swallowed by `try`: the host recorded it either way.
fn both(attempt: &str) -> [CodeCode; 2] {
    [
        refused(&body(attempt)),
        refused(&body(&format!("try {{ {attempt}; }} catch (e) {{}}"))),
    ]
}

#[test]
fn files_and_the_host_are_out_of_reach() {
    for attempt in [
        "require('fs').readFileSync('/etc/passwd')",
        "process.env.HOME",
        "Deno.readTextFileSync('/etc/passwd')",
        "std.loadFile('/etc/passwd')",
        "os.open('/etc/passwd')",
    ] {
        assert_eq!(both(attempt), [CodeCode::File; 2], "{attempt}");
    }
    // The module system is closed: no import resolves.
    for import in [
        "import { readFileSync } from 'fs';",
        "import fs from 'node:fs';",
        "import * as std from 'qjs:std';",
        "import x from './other.js';",
    ] {
        let js = format!("{import}\nexport function evaluate() {{ return {{}}; }}");
        assert_eq!(refused(&js), CodeCode::Import, "{import}");
    }
}

#[test]
fn the_network_is_out_of_reach() {
    for attempt in [
        "fetch('https://example.com')",
        "new XMLHttpRequest()",
        "new WebSocket('wss://example.com')",
        "navigator.sendBeacon('https://example.com')",
    ] {
        assert_eq!(both(attempt), [CodeCode::Network; 2], "{attempt}");
    }
    let js = "import x from 'https://example.com/x.js';\nexport function evaluate() { return {}; }";
    assert_eq!(refused(js), CodeCode::Import);
    // A dynamic import starts asynchronous work that never runs: refused.
    assert_eq!(
        refused(&body("import('https://example.com/x.js')")),
        CodeCode::Async
    );
}

#[test]
fn the_clock_is_out_of_reach() {
    for attempt in [
        "Date.now()",
        "new Date()",
        "performance.now()",
        "setTimeout(() => {}, 0)",
        "queueMicrotask(() => {})",
        "globalThis.Date",
        "Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 10)",
    ] {
        assert_eq!(both(attempt), [CodeCode::Clock; 2], "{attempt}");
    }
}

#[test]
fn randomness_comes_only_from_the_seed() {
    // No seed in the contract: Math.random is a violation, swallowed or not.
    assert_eq!(both("Math.random()"), [CodeCode::Random; 2]);
    // It cannot be replaced: the module is strict, the property frozen.
    assert_eq!(
        refused(&body("Math.random = () => 0.5")),
        CodeCode::Exception
    );
    // With a seed: the same sequence on every run, another for another seed.
    let js = "export function evaluate() { return { a: Math.random(), b: Math.random() }; }";
    let at = |seed| run(js.as_bytes(), "evaluate", &input(0, Some(seed)), LIMITS).unwrap();
    assert_eq!(at(7), at(7));
    assert_ne!(at(7), at(8));
    // The sequence restarts on every call: frame 30 sees what frame 0 saw.
    let later = run(js.as_bytes(), "evaluate", &input(30, Some(7)), LIMITS).unwrap();
    assert_eq!(later, at(7));
}

#[test]
fn an_endless_loop_runs_out_of_fuel() {
    for attempt in [
        "while (true) {}",
        "for (;;) { try { throw 1; } catch (e) {} }",
        "const f = () => f2(); const f2 = () => { for (;;) {} }; f()",
        // Catastrophic backtracking: the regex engine polls too.
        "/(a+)+$/.test('a'.repeat(40) + 'b')",
    ] {
        assert_eq!(refused(&body(attempt)), CodeCode::TimeLimit, "{attempt}");
    }
}

#[test]
fn a_memory_bomb_hits_the_memory_limit() {
    for attempt in [
        "const a = []; for (;;) a.push(new Array(1e5).fill(0))",
        "let s = 'x'; for (;;) s += s",
        "new ArrayBuffer(1 << 30)",
    ] {
        assert_eq!(refused(&body(attempt)), CodeCode::MemoryLimit, "{attempt}");
    }
    // Catching the failure and trying again only ends at the fuel limit.
    let retry = "const a = []; for (;;) { try { a.push(new Array(1e5).fill(0)); } catch (e) {} }";
    assert_eq!(refused(&body(retry)), CodeCode::TimeLimit);
}

#[test]
fn deep_recursion_hits_the_stack_limit() {
    assert_eq!(
        refused(&body("const f = (n) => f(n + 1) + 1; f(0)")),
        CodeCode::StackLimit
    );
}

/// Only the language is in scope: no host object, no clock, no collector.
#[test]
fn the_global_scope_is_the_language_alone() {
    let js = "export function evaluate() {
        throw new Error(Object.getOwnPropertyNames(globalThis).sort().join(' '));
    }";
    let message = eval(js).unwrap_err().message;
    let names: Vec<&str> = message.trim_start_matches("Error: ").split(' ').collect();
    for absent in ["WeakRef", "FinalizationRegistry", "console", "gc"] {
        assert!(!names.contains(&absent), "{absent} is in scope: {message}");
    }
    for present in ["Math", "JSON", "Map", "Float64Array", "Date", "fetch"] {
        assert!(names.contains(&present), "{present} is missing: {message}");
    }
}

#[test]
fn async_work_and_bad_modules_are_refused_by_name() {
    let cases = [
        (
            "export async function evaluate() { return {}; }",
            CodeCode::Async,
        ),
        (
            "export function evaluate() { Promise.resolve().then(() => {}); return {}; }",
            CodeCode::Async,
        ),
        (
            "await 0; export function evaluate() { return {}; }",
            CodeCode::Async,
        ),
        ("export function evaluate( { return {}; }", CodeCode::Syntax),
        ("export function other() { return {}; }", CodeCode::Entry),
        ("export const evaluate = 3;", CodeCode::Entry),
        (
            "export function evaluate() { throw new TypeError('no'); }",
            CodeCode::Exception,
        ),
        (
            "throw new Error('top'); export function evaluate() {}",
            CodeCode::Exception,
        ),
        (
            "export function evaluate() { return 3; }",
            CodeCode::BadOutput,
        ),
        (
            "export function evaluate() { return undefined; }",
            CodeCode::BadOutput,
        ),
        (
            "export function evaluate() { return { opacity: NaN }; }",
            CodeCode::BadOutput,
        ),
        (
            "export function evaluate() { return { 'Not An Id': 1 }; }",
            CodeCode::UndeclaredProperty,
        ),
    ];
    for (js, code) in cases {
        assert_eq!(refused(js), code, "{js}");
    }
}

/// The engine survives running out of memory anywhere: QuickJS-ng 0.16.2 leaks an array
/// element when `JSON.stringify` cannot allocate an index string, and its leak assertion would
/// abort the process. Built with NDEBUG (ADR 0045), every limit in the sweep ends in a result
/// or a coded rejection.
#[test]
fn running_out_of_memory_anywhere_does_not_crash_the_engine() {
    let js = "export function evaluate() {
        const a = [];
        for (let i = 0; i < 300; i++) a.push({ x: i, y: [i, i] });
        return { opacity: JSON.stringify(a).length > 0 ? 1 : 0 };
    }";
    let mut outcomes = std::collections::BTreeSet::new();
    for memory_bytes in (150_000..400_000).step_by(16) {
        let limits = Limits {
            memory_bytes,
            ..LIMITS
        };
        let out = run(js.as_bytes(), "evaluate", &input(0, None), limits);
        outcomes.insert(out.map_or_else(|e| e.code.as_str(), |_| "ok"));
    }
    assert!(
        outcomes.contains("ok") && outcomes.contains("memory_limit"),
        "{outcomes:?}"
    );
}
