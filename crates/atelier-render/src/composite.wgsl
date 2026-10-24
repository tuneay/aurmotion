// The linear float compositor (ADR 0031): premultiplied RGBA f32 in a storage buffer.

struct Op {
    // Premultiplied linear color.
    color: vec4<f32>,
    width: u32,
    height: u32,
    // 1 if `coverage` holds the source's coverage in its alpha, 0 for the whole frame.
    covered: u32,
    pad: u32,
}

@group(0) @binding(0) var<uniform> op: Op;
@group(0) @binding(1) var<storage, read_write> frame: array<vec4<f32>>;
@group(0) @binding(2) var coverage: texture_2d<f32>;

// Porter-Duff source-over: dst = src + dst · (1 − src.a).
@compute @workgroup_size(8, 8)
fn over(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= op.width || id.y >= op.height {
        return;
    }
    var c = 1.0;
    if op.covered != 0u {
        c = textureLoad(coverage, vec2<i32>(id.xy), 0).a;
    }
    let src = op.color * c;
    let i = id.y * op.width + id.x;
    frame[i] = src + frame[i] * (1.0 - src.a);
}
