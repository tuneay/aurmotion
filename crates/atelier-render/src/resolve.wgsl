// Supersampled coverage resolved to the frame (ADR 0069): separable, in linear light, the
// weights summing to exactly 1 in the order this loop sums them; samples past the frame repeat
// the edge sample. Under an open shutter each instant adds its weighted share (ADR 0070). Then
// source-over with the resolved coverage, as composite.wgsl's `over`.

struct Resolve {
    // The frame's size, px.
    width: u32,
    height: u32,
    // Samples per pixel along each axis.
    factor: u32,
    // How many taps, and the first tap's offset from factor · x.
    taps: u32,
    first: i32,
    // 1: add to what the buffer holds (another instant under the shutter); 0: write.
    add: u32,
    // The resolved coverage's weight: 1, or an instant's share (ADR 0070).
    weight: f32,
    // The rows pass's band: its first sample row and its height.
    first_row: u32,
    band: u32,
    pad0: u32,
    pad1: u32,
    pad2: u32,
}

@group(0) @binding(0) var<uniform> r: Resolve;
@group(0) @binding(1) var<storage, read> weights: array<f32>;
@group(0) @binding(2) var coverage: texture_2d<f32>;
@group(0) @binding(3) var<storage, read_write> across_out: array<f32>;
@group(0) @binding(4) var<storage, read> down_in: array<f32>;
@group(0) @binding(5) var<storage, read_write> resolved: array<f32>;

// Along rows: one value per frame column and sample row, for the band's rows; `coverage` holds
// the band alone.
@compute @workgroup_size(8, 8)
fn across(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= r.width || id.y >= r.band {
        return;
    }
    let last = i32(r.width * r.factor) - 1;
    let base = i32(id.x * r.factor) + r.first;
    var acc = 0.0;
    for (var t = 0u; t < r.taps; t++) {
        let j = clamp(base + i32(t), 0, last);
        acc += weights[t] * textureLoad(coverage, vec2<i32>(j, i32(id.y)), 0).a;
    }
    across_out[(r.first_row + id.y) * r.width + id.x] = acc;
}

// Down columns: one value per frame pixel.
@compute @workgroup_size(8, 8)
fn down(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= r.width || id.y >= r.height {
        return;
    }
    let last = i32(r.height * r.factor) - 1;
    let base = i32(id.y * r.factor) + r.first;
    var acc = 0.0;
    for (var t = 0u; t < r.taps; t++) {
        let j = clamp(base + i32(t), 0, last);
        acc += weights[t] * down_in[u32(j) * r.width + id.x];
    }
    let i = id.y * r.width + id.x;
    let v = r.weight * acc;
    if r.add != 0u {
        resolved[i] = resolved[i] + v;
    } else {
        resolved[i] = v;
    }
}

struct Op {
    // Premultiplied linear color.
    color: vec4<f32>,
    width: u32,
    height: u32,
    covered: u32,
    pad: u32,
}

@group(0) @binding(6) var<uniform> op: Op;
@group(0) @binding(7) var<storage, read_write> frame: array<vec4<f32>>;
@group(0) @binding(8) var<storage, read> cover: array<f32>;

// Porter-Duff source-over: dst = src + dst · (1 − src.a), the coverage resolved.
@compute @workgroup_size(8, 8)
fn over_resolved(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= op.width || id.y >= op.height {
        return;
    }
    let i = id.y * op.width + id.x;
    let src = op.color * cover[i];
    frame[i] = src + frame[i] * (1.0 - src.a);
}
