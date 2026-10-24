//! WGSL modules: validated with naga, the shader front end wgpu already runs (ADR 0047).
//! Running a shader is the render graph's shader node (ADR 0071); validation is the contract's.

use naga::valid::{Capabilities, ValidationFlags, Validator};

use crate::{CodeCode, CodeError};

/// Checks that `source` is valid WGSL with no extension capability and that `entry` is one of
/// its entry points or functions.
///
/// # Errors
///
/// `shader`, with naga's report.
pub fn validate_wgsl(source: &[u8], entry: &str) -> Result<(), CodeError> {
    let bad = |m: String| CodeError::new(CodeCode::Shader, m);
    let text = std::str::from_utf8(source).map_err(|e| bad(format!("not UTF-8: {e}")))?;
    let module = naga::front::wgsl::parse_str(text).map_err(|e| bad(e.emit_to_string(text)))?;
    Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .map_err(|e| bad(e.emit_to_string(text)))?;
    let named = module.entry_points.iter().any(|e| e.name == entry)
        || module
            .functions
            .iter()
            .any(|(_, f)| f.name.as_deref() == Some(entry));
    if named {
        Ok(())
    } else {
        Err(bad(format!("no entry point or function `{entry}`")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHADE: &str = "
fn shade(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let d = length(p - size * 0.5);
    let a = clamp(1.0 - d / 100.0, 0.0, 1.0);
    return vec4<f32>(a, a, a, a);
}
";

    #[test]
    fn valid_wgsl_with_its_entry_passes() {
        validate_wgsl(SHADE.as_bytes(), "shade").unwrap();
    }

    #[test]
    fn invalid_wgsl_is_refused_by_name() {
        let cases = [
            // Does not parse.
            ("fn shade( -> {", "shade"),
            // Parses, does not validate: a vec4 returned as a float.
            ("fn shade() -> f32 { return vec4<f32>(1.0); }", "shade"),
            // Valid, but the entry is missing.
            (SHADE, "fragment"),
            // Not UTF-8.
            ("\u{0}", "shade"),
        ];
        for (source, entry) in cases {
            let bytes: Vec<u8> = if source == "\u{0}" {
                vec![0xff, 0xfe]
            } else {
                source.as_bytes().to_vec()
            };
            let e = validate_wgsl(&bytes, entry).unwrap_err();
            assert_eq!(e.code, CodeCode::Shader, "{source}: {e}");
        }
    }
}
