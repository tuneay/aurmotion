//! The shader node's ABI (ADR 0071): what a code-backed primitive's WGSL module is given and
//! what it gives back.
//!
//! The module is a library of functions. Its entry is one of them, with this signature:
//!
//! ```wgsl
//! fn entry(p: vec2<f32>, size: vec2<f32>, t: f32, seed: u32, v: array<vec4<f32>, 32>) -> vec4<f32>
//! ```
//!
//! - `p`: the point of the layer's own plane the pixel's center shows, px: the pixel's center
//!   on the canvas (`x + ½`, `y + ½`) through the inverse of the layer's placement. A layer is
//!   placed only by the film's camera (ADR 0096); without one, `p` is the pixel's center.
//! - `size`: the canvas, px.
//! - `t`: seconds since the layer's start, at the frame.
//! - `seed`: the layer's randomness for this frame, from its contract's seed and the frame's
//!   number ([`frame_seed`]). Nothing else is random; there is no clock.
//! - `v`: the layer's parameter values ([`SLOTS`] slots), packed by the engine in the order of
//!   their names: a number takes one slot (`x`; px as px, milli as a thousandth, mdeg as
//!   degrees, an int or a bool as itself); a color one (linear RGB, alpha 1); a palette
//!   [`PALETTE_SLOTS`]: its count in `x`, then 16 colors, the last repeated past its end.
//! - It returns the layer's light at `p`: linear, premultiplied RGBA. The engine multiplies it
//!   by the layer's opacity and composites it source-over.
//!
//! The engine appends its own compute entry, whose names begin `atelier_` ([`program`]). A
//! module declares no entry point, no global variable (its inputs are the ABI's) and no name
//! that begins `atelier_`; the module and the engine's entry are validated together, so an
//! entry of another signature is refused by name.

use naga::valid::{Capabilities, ValidationFlags, Validator};

use crate::{CodeCode, CodeError};

/// The ABI's version, as the render record names it.
pub const SHADER_ABI: &str = "atelier shader abi 1: fn(p, size, t, seed, v: array<vec4<f32>, 32>) -> vec4<f32>, linear premultiplied";

/// Value slots the entry takes.
pub const SLOTS: usize = 32;

/// Slots a palette takes: its count, then sixteen colors.
pub const PALETTE_SLOTS: usize = 17;

/// The module with the engine's entry after it: one compute invocation per pixel calls
/// `entry` and composites what it returns over the frame.
#[must_use]
pub fn program(source: &str, entry: &str) -> String {
    format!(
        "{source}

// The engine's entry (ADR 0071).
struct AtelierShaderInput {{
    size: vec2<f32>,
    t: f32,
    seed: u32,
    opacity: f32,
    width: u32,
    height: u32,
    pad: u32,
    place: vec4<f32>,
    v: array<vec4<f32>, {SLOTS}>,
}}

@group(0) @binding(0) var<uniform> atelier_input: AtelierShaderInput;
@group(0) @binding(1) var<storage, read_write> atelier_frame: array<vec4<f32>>;

@compute @workgroup_size(8, 8)
fn atelier_main(@builtin(global_invocation_id) atelier_id: vec3<u32>) {{
    if atelier_id.x >= atelier_input.width || atelier_id.y >= atelier_input.height {{
        return;
    }}
    let atelier_p = (vec2<f32>(f32(atelier_id.x) + 0.5, f32(atelier_id.y) + 0.5) - atelier_input.place.xy) / atelier_input.place.z;
    let atelier_src = {entry}(atelier_p, atelier_input.size, atelier_input.t, atelier_input.seed, atelier_input.v) * atelier_input.opacity;
    let atelier_i = atelier_id.y * atelier_input.width + atelier_id.x;
    atelier_frame[atelier_i] = atelier_src + atelier_frame[atelier_i] * (1.0 - atelier_src.a);
}}
"
    )
}

/// Checks a shader module against the ABI: valid WGSL with no extension capability (ADR 0047),
/// no entry point, no global variable, no `atelier_` name, and an `entry` the engine's entry can
/// call.
///
/// # Errors
///
/// `shader`, naming what is wrong, with naga's report where it has one.
pub fn check_shader(source: &[u8], entry: &str) -> Result<(), CodeError> {
    let bad = |m: String| CodeError::new(CodeCode::Shader, m);
    let text = std::str::from_utf8(source).map_err(|e| bad(format!("not UTF-8: {e}")))?;
    crate::validate_wgsl(source, entry)?;
    let module = naga::front::wgsl::parse_str(text).map_err(|e| bad(e.emit_to_string(text)))?;
    if let Some(e) = module.entry_points.first() {
        return Err(bad(format!(
            "entry point `{}`: a shader module is functions only; the engine owns the entry",
            e.name
        )));
    }
    if let Some((_, g)) = module.global_variables.iter().next() {
        return Err(bad(format!(
            "global variable `{}`: a shader module's inputs are the ABI's",
            g.name.as_deref().unwrap_or("?")
        )));
    }
    let names = module
        .functions
        .iter()
        .filter_map(|(_, f)| f.name.as_deref())
        .chain(module.types.iter().filter_map(|(_, t)| t.name.as_deref()))
        .chain(
            module
                .constants
                .iter()
                .filter_map(|(_, c)| c.name.as_deref()),
        );
    for name in names {
        if name.starts_with("atelier_") || name.starts_with("AtelierShader") {
            return Err(bad(format!(
                "`{name}`: names beginning `atelier_` are the engine's"
            )));
        }
    }
    let whole = program(text, entry);
    let module = naga::front::wgsl::parse_str(&whole).map_err(|e| {
        bad(format!(
            "`{entry}` does not take the ABI's arguments: {}",
            e.emit_to_string(&whole)
        ))
    })?;
    Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .map_err(|e| {
            bad(format!(
                "`{entry}` does not take the ABI's arguments: {}",
                e.emit_to_string(&whole)
            ))
        })?;
    Ok(())
}

/// A layer's randomness for a frame: its seed and the frame's number, mixed (`SplitMix64`'s
/// finalizer), the high half.
#[must_use]
pub fn frame_seed(seed: i64, frame: i64) -> u32 {
    let mut z = seed
        .cast_unsigned()
        .wrapping_mul(0x9e37_79b9_7f4a_7c15)
        .wrapping_add(frame.cast_unsigned());
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    u32::try_from(z >> 32).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "
fn ramp(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
fn shade(p: vec2<f32>, size: vec2<f32>, t: f32, seed: u32, v: array<vec4<f32>, 32>) -> vec4<f32> {
    var values = v;
    let a = ramp(p.x / size.x) * values[0].x;
    return vec4<f32>(a, a, a, 1.0);
}
";

    #[test]
    fn a_module_of_the_abi_passes() {
        check_shader(GOOD.as_bytes(), "shade").unwrap();
    }

    #[test]
    fn what_breaks_the_abi_is_refused_by_name() {
        let cases = [
            // Not WGSL.
            ("fn shade( -> {", "shade", "expected"),
            // Another signature.
            (
                "fn shade(p: vec2<f32>) -> vec4<f32> { return vec4<f32>(p, 0.0, 1.0); }",
                "shade",
                "ABI",
            ),
            // A binding of its own.
            (
                "@group(0) @binding(3) var<uniform> mine: vec4<f32>;\nfn shade(p: vec2<f32>, size: vec2<f32>, t: f32, seed: u32, v: array<vec4<f32>, 32>) -> vec4<f32> { return mine; }",
                "shade",
                "global variable",
            ),
            // An entry point of its own.
            (
                "@compute @workgroup_size(1) fn go() {}\nfn shade(p: vec2<f32>, size: vec2<f32>, t: f32, seed: u32, v: array<vec4<f32>, 32>) -> vec4<f32> { return vec4<f32>(0.0); }",
                "shade",
                "entry point",
            ),
            // The engine's names.
            (
                "fn atelier_main() {}\nfn shade(p: vec2<f32>, size: vec2<f32>, t: f32, seed: u32, v: array<vec4<f32>, 32>) -> vec4<f32> { return vec4<f32>(0.0); }",
                "shade",
                "engine's",
            ),
        ];
        for (source, entry, says) in cases {
            let e = check_shader(source.as_bytes(), entry).unwrap_err();
            assert_eq!(e.code, CodeCode::Shader, "{source}: {e}");
            assert!(e.to_string().contains(says), "{source}: {e}");
        }
    }

    #[test]
    fn frame_seeds_differ_by_frame_and_by_seed() {
        assert_eq!(frame_seed(7, 3), frame_seed(7, 3));
        assert_ne!(frame_seed(7, 3), frame_seed(7, 4));
        assert_ne!(frame_seed(7, 3), frame_seed(8, 3));
    }
}
