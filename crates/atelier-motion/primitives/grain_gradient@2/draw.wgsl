// grain_gradient@2 (ADR 0071): the palette laid along the canvas's diagonal in linear light,
// drifting `flow` diagonals a second and mirrored at its ends, with film grain new every frame.
//
// Its values, in the order of the parameter names (atelier shader abi 1):
//   v[0].x      flow: diagonals a second
//   v[1].x      grain: σ in 8-bit codes on a mid-gray ground
//   v[2].x      the palette's count; v[3..19] its colors, linear
//   v[19].x     seed (the frame's own comes as `seed`)
//
// Grain (ADR 0049, measured on the references): its σ is constant in coded values, so in linear
// light it follows the light, σ_L ∝ L^0.58; color grain at 0.46 of the luma grain; one fresh
// draw a pixel a frame.

// A well-mixed 32-bit integer (Wellons' lowbias32).
fn mix32(x: u32) -> u32 {
    var v = x;
    v ^= v >> 16u;
    v *= 0x7feb352du;
    v ^= v >> 15u;
    v *= 0x846ca68bu;
    v ^= v >> 16u;
    return v;
}

// Uniform on [0, 1) from the frame's seed and a counter.
fn uniform01(seed: u32, i: u32) -> f32 {
    return f32(mix32(seed ^ mix32(i)) >> 8u) / 16777216.0;
}

// Near-normal, unit variance: four uniforms summed, centered, scaled by √3.
fn normal(seed: u32, i: u32) -> f32 {
    let s = uniform01(seed, 4u * i) + uniform01(seed, 4u * i + 1u) + uniform01(seed, 4u * i + 2u)
        + uniform01(seed, 4u * i + 3u);
    return (s - 2.0) * 1.7320508;
}

// The palette at u in [0, 1]: smooth from stop to stop, so no stop shows as a crease.
fn palette_at(values: array<vec4<f32>, 32>, u: f32) -> vec3<f32> {
    var v = values;
    let count = max(u32(v[2].x), 1u);
    if count == 1u {
        return v[3].rgb;
    }
    let s = clamp(u, 0.0, 1.0) * f32(count - 1u);
    let i = min(u32(floor(s)), count - 2u);
    let f = s - f32(i);
    let k = f * f * (3.0 - 2.0 * f);
    return mix(v[3u + i].rgb, v[4u + i].rgb, k);
}

fn shade(p: vec2<f32>, size: vec2<f32>, t: f32, seed: u32, v: array<vec4<f32>, 32>) -> vec4<f32> {
    var values = v;
    let flow = values[0].x;
    let grain = values[1].x;
    // Along the diagonal, 0 at the top-left corner, 1 at the bottom-right; mirrored every
    // diagonal so the drift never jumps.
    let d = dot(p / size, vec2<f32>(0.5, 0.5)) + flow * t;
    let u = abs(d - 2.0 * floor(0.5 * d + 0.5));
    var rgb = palette_at(values, u);
    if grain > 0.0 {
        // σ in linear light at mid gray (L = 0.214, sRGB 0.5): grain codes / 255 times the
        // sRGB curve's slope there (0.925); elsewhere it follows L^0.58.
        let k = grain / 255.0 * 0.925 / pow(0.214, 0.58);
        let light = max(dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0001);
        let sigma = k * pow(light, 0.58);
        let pixel = u32(p.x) + u32(p.y) * 65536u;
        let luma = normal(seed, 4u * pixel);
        let chroma = vec3<f32>(
            normal(seed, 4u * pixel + 1u),
            normal(seed, 4u * pixel + 2u),
            normal(seed, 4u * pixel + 3u),
        );
        rgb = max(rgb + sigma * (vec3<f32>(luma) + 0.46 * chroma), vec3<f32>(0.0));
    }
    return vec4<f32>(rgb, 1.0);
}
