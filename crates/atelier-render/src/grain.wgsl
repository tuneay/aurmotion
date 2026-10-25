// The film's grain (`film.grain`, ADR 0095): ADR 0049's measured model over the composited
// frame, in linear light, after the last node and before the output transform. It is
// `grain_gradient@2`'s grain (ADR 0071) on every pixel: σ constant in coded values, so in
// linear light σ_L ∝ L^0.58; color grain at 0.46 of the luma grain; one fresh draw a pixel a
// frame, at the output pixel's size.

struct Input {
    width: u32,
    height: u32,
    // The frame's draw: the document's seed mixed with the frame's number.
    seed: u32,
    // σ on each channel in full-range 8-bit codes on a mid-gray ground.
    sigma: f32,
}

@group(0) @binding(0) var<uniform> input: Input;
@group(0) @binding(1) var<storage, read_write> frame: array<vec4<f32>>;

// The film's own stream: a layer's grain whose seed is the film's draws other grain, so the two
// add as independent noise (ADR 0095).
const FILM_STREAM: u32 = 0x66696c6du;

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

// Uniform on [0, 1) from the stream's seed and a counter.
fn uniform01(seed: u32, i: u32) -> f32 {
    return f32(mix32(seed ^ mix32(i)) >> 8u) / 16777216.0;
}

// Near-normal, unit variance: four uniforms summed, centered, scaled by √3.
fn normal(seed: u32, i: u32) -> f32 {
    let s = uniform01(seed, 4u * i) + uniform01(seed, 4u * i + 1u) + uniform01(seed, 4u * i + 2u)
        + uniform01(seed, 4u * i + 3u);
    return (s - 2.0) * 1.7320508;
}

@compute @workgroup_size(8, 8)
fn film_grain(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= input.width || id.y >= input.height {
        return;
    }
    let i = id.y * input.width + id.x;
    let p = frame[i];
    if p.a <= 0.0 {
        return;
    }
    let rgb = p.rgb / p.a;
    // σ in linear light at mid gray (L = 0.214, sRGB 0.5): codes / 255 times the sRGB curve's
    // slope there (0.925); elsewhere it follows L^0.58.
    let k = input.sigma / 255.0 * 0.925 / pow(0.214, 0.58);
    let light = max(dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0001);
    let sigma = k * pow(light, 0.58);
    let seed = mix32(input.seed ^ FILM_STREAM);
    let pixel = id.x + id.y * 65536u;
    let luma = normal(seed, 4u * pixel);
    let chroma = vec3<f32>(
        normal(seed, 4u * pixel + 1u),
        normal(seed, 4u * pixel + 2u),
        normal(seed, 4u * pixel + 3u),
    );
    let grained = max(rgb + sigma * (vec3<f32>(luma) + 0.46 * chroma), vec3<f32>(0.0));
    frame[i] = vec4<f32>(grained * p.a, p.a);
}
