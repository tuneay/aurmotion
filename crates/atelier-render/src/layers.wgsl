// A layer's effects (ADR 0084): a Gaussian blur of a resolved coverage, separable, the frame's
// edges repeated; a source-over whose coverage a mask multiplies; a group's frame merged onto the
// frame below it under a mask. Every pixel is computed alone, sums run in a fixed order and the
// blur's weights add to exactly 1 in that order.

struct Blur {
    width: u32,
    height: u32,
    // How many taps, and the first tap's offset from the pixel.
    taps: u32,
    first: i32,
    // 0: along rows; 1: down columns.
    vertical: u32,
    pad0: u32,
    pad1: u32,
    pad2: u32,
}

@group(0) @binding(0) var<uniform> b: Blur;
@group(0) @binding(1) var<storage, read> weights: array<f32>;
@group(0) @binding(2) var<storage, read> blur_in: array<f32>;
@group(0) @binding(3) var<storage, read_write> blur_out: array<f32>;

@compute @workgroup_size(8, 8)
fn blur(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= b.width || id.y >= b.height {
        return;
    }
    var acc = 0.0;
    if b.vertical == 0u {
        let last = i32(b.width) - 1;
        for (var t = 0u; t < b.taps; t++) {
            let j = clamp(i32(id.x) + b.first + i32(t), 0, last);
            acc += weights[t] * blur_in[id.y * b.width + u32(j)];
        }
    } else {
        let last = i32(b.height) - 1;
        for (var t = 0u; t < b.taps; t++) {
            let j = clamp(i32(id.y) + b.first + i32(t), 0, last);
            acc += weights[t] * blur_in[u32(j) * b.width + id.x];
        }
    }
    blur_out[id.y * b.width + id.x] = acc;
}

struct Over {
    // Premultiplied linear color.
    color: vec4<f32>,
    width: u32,
    height: u32,
    // 1 if `cover` holds the source's coverage, 0 for the whole frame.
    covered: u32,
    pad: u32,
}

@group(0) @binding(4) var<uniform> o: Over;
@group(0) @binding(5) var<storage, read_write> dst: array<vec4<f32>>;
@group(0) @binding(6) var<storage, read> cover: array<f32>;
@group(0) @binding(7) var<storage, read> mask: array<f32>;

// Porter-Duff source-over: dst = src + dst · (1 − src.a), the source's coverage times the mask's.
@compute @workgroup_size(8, 8)
fn over_masked(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= o.width || id.y >= o.height {
        return;
    }
    let i = id.y * o.width + id.x;
    var c = mask[i];
    if o.covered != 0u {
        c = cover[i] * mask[i];
    }
    let src = o.color * c;
    dst[i] = src + dst[i] * (1.0 - src.a);
}

struct Merge {
    width: u32,
    height: u32,
    pad0: u32,
    pad1: u32,
}

@group(0) @binding(8) var<uniform> m: Merge;
@group(0) @binding(9) var<storage, read> grouped: array<vec4<f32>>;

// A group's frame, premultiplied, times the mask, source-over onto the frame below.
@compute @workgroup_size(8, 8)
fn merge(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= m.width || id.y >= m.height {
        return;
    }
    let i = id.y * m.width + id.x;
    let src = grouped[i] * mask[i];
    dst[i] = src + dst[i] * (1.0 - src.a);
}
