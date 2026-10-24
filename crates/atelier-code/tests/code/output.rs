//! The output contract: declared properties only, each in its channel's form and range.

use atelier_code::{CodeCode, Resolved, resolve};
use atelier_motion::{Contract, read_contract};

use crate::eval;

/// A code-backed contract that declares one property per channel kind the tests need.
fn contract() -> Contract {
    let h = "0".repeat(64);
    let json = format!(
        r#"{{
  "id": "probe@1", "stage": "defined",
  "about": "A test primitive.", "when": "Tests.", "not_when": "Films.",
  "techniques": [], "text_roles": ["none"],
  "props": {{
    "color": {{ "token": {{ "kinds": ["color"] }} }},
    "count": {{ "int": {{}} }}
  }},
  "animatable": [],
  "ambient": {{ "drift": "translate", "glow": "blur" }},
  "slots": {{
    "enter": {{ "roles": ["enter"], "does": "Grows.", "props": {{}},
      "animates": {{ "rays": "content", "size": "scale", "offset": "translate" }} }},
    "exit": {{ "roles": ["exit"], "does": "Fades.", "props": {{}},
      "animates": {{ "opacity": "opacity", "fade": "opacity" }} }}
  }},
  "reading": "none", "rules": {{}}, "randomness": "none",
  "behavior": {{ "code": {{ "modules": [{{ "kind": "logic", "language": "typescript",
    "path": "probe@1/logic.ts", "hash": "{h}", "entry": "evaluate",
    "compiled": {{ "path": "probe@1/logic.js", "hash": "{h}" }} }}] }} }}
}}"#
    );
    read_contract("probe@1", &json).unwrap()
}

fn resolved(values: &str) -> Result<Resolved, atelier_code::CodeError> {
    let js = format!("export function evaluate() {{ return {values}; }}");
    resolve(&contract(), &eval(&js).unwrap())
}

#[test]
fn channels_combine_as_the_evaluator_does() {
    let layer = resolved(
        "{ opacity: 0.5, fade: 0.5, size: 2, offset: [10, 20], drift: [1, -1],
           rays: { ink: 'color', paths: [{ rule: 'non_zero',
             segs: [{ move: [0, 0] }, { line: [10, 0] }, { quad: [[10, 10], [0, 10]] }, 'close'] }] } }",
    )
    .unwrap();
    assert_eq!(layer.opacity, 0.25);
    assert_eq!(layer.scale, 2.0);
    assert_eq!(layer.translate, [11.0, 19.0]);
    assert_eq!(layer.drawing.unwrap().paths[0].segs.len(), 4);
    // Nothing returned: nothing moves, nothing is drawn.
    let still = resolved("{}").unwrap();
    assert_eq!(
        (still.opacity, still.scale, still.translate),
        (1.0, 1.0, [0.0, 0.0])
    );
    assert!(still.drawing.is_none());
}

#[test]
fn outputs_that_break_the_contract_are_refused_by_name() {
    let cases = [
        ("{ wobble: 1 }", CodeCode::UndeclaredProperty),
        ("{ count: 1 }", CodeCode::UndeclaredProperty),
        ("{ opacity: 1.5 }", CodeCode::OutputRange),
        ("{ opacity: -0.1 }", CodeCode::OutputRange),
        ("{ size: -1 }", CodeCode::OutputRange),
        ("{ opacity: [1, 1] }", CodeCode::BadOutput),
        ("{ offset: 3 }", CodeCode::BadOutput),
        ("{ rays: 1 }", CodeCode::BadOutput),
        ("{ glow: 4 }", CodeCode::UnsupportedChannel),
        ("{ rays: { ink: 'count', paths: [] } }", CodeCode::BadOutput),
        (
            "{ rays: { ink: 'color', paths: [], extra: 1 } }",
            CodeCode::BadOutput,
        ),
        (
            "{ rays: { ink: 'color', paths: [{ rule: 'winding', segs: [] }] } }",
            CodeCode::BadOutput,
        ),
        (
            "{ rays: { ink: 'color', paths: [{ rule: 'even_odd', segs: Array(65537).fill('close') }] } }",
            CodeCode::OutputRange,
        ),
    ];
    for (values, code) in cases {
        let js = format!("export function evaluate() {{ return {values}; }}");
        let got = eval(&js).and_then(|out| resolve(&contract(), &out));
        assert_eq!(got.map(|_| ()).unwrap_err().code, code, "{values}");
    }
}
