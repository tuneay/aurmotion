// The output transform (ADR 0032): linear premultiplied f32 → sRGB-encoded f32.

struct Size {
    width: u32,
    height: u32,
    pad0: u32,
    pad1: u32,
}

@group(0) @binding(0) var<uniform> size: Size;
@group(0) @binding(1) var<storage, read> linear: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> encoded: array<vec4<f32>>;

// The sRGB transfer function (IEC 61966-2-1), on [0, 1].
fn oetf(v: f32) -> f32 {
    let x = clamp(v, 0.0, 1.0);
    return select(1.055 * pow(x, 1.0 / 2.4) - 0.055, 12.92 * x, x <= 0.0031308);
}

// Output transform: unpremultiply, then encode. Quantization happens on the CPU.
@compute @workgroup_size(8, 8)
fn encode(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= size.width || id.y >= size.height {
        return;
    }
    let i = id.y * size.width + id.x;
    let p = linear[i];
    var rgb = p.rgb;
    if p.a > 0.0 {
        rgb = p.rgb / p.a;
    }
    encoded[i] = vec4<f32>(oetf(rgb.r), oetf(rgb.g), oetf(rgb.b), p.a);
}
