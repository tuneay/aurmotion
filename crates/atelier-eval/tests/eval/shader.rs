//! A primitive drawn by its shader (ADR 0071): its parameters in the order of their names, the
//! frame's seed, the time.

use atelier_eval::{Content, ShaderValue};

use crate::common::{at, film};

fn ground(grain: i64, seed: i64) -> String {
    format!(
        r#""ground": {{
      "kind": "layer", "parent": "film", "order": "a", "use": "grain_gradient@2",
      "text_role": "none", "timing": {{ "mode": "fixed", "duration": {{ "ms": 1000 }} }},
      "props": {{ "palette": {{ "token": "palette.dusk" }}, "grain": {{ "milli": {grain} }},
        "flow": {{ "milli": 250 }}, "seed": {{ "int": {seed} }} }},
      "motions": {{}}, "keyframes": {{}}
    }}"#
    )
}

fn shader(doc: &atelier_doc::Document, frame: i64) -> (String, Vec<ShaderValue>, u32, f64) {
    match at(doc, frame).unwrap().layers.remove(0).content {
        Content::Shader {
            program,
            values,
            seed,
            seconds,
        } => (program, values, seed, seconds),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_shader_layer_takes_its_values_by_name_and_its_seed_by_frame() {
    let doc = film(&ground(770, 7), "");
    let (program, values, seed, seconds) = shader(&doc, 15);
    // flow, grain, palette, seed: milli as a thousandth.
    assert_eq!(
        values,
        [
            ShaderValue::Number(0.25),
            ShaderValue::Number(0.77),
            ShaderValue::Palette(vec![
                atelier_doc::Srgb::new("#101418").unwrap(),
                atelier_doc::Srgb::new("#2a3440").unwrap()
            ]),
            ShaderValue::Number(7.0),
        ]
    );
    assert!((seconds - 0.5).abs() < 1e-12, "{seconds}");
    assert!(program.contains("fn shade(") && program.contains("fn atelier_main("));
    assert_eq!(seed, atelier_code::shader::frame_seed(7, 15));
    // Another frame, another seed; another layer seed, another too.
    assert_ne!(shader(&doc, 16).2, seed);
    assert_ne!(shader(&film(&ground(770, 8), ""), 15).2, seed);
}
