// The presenter's one pipeline (ADR 0068): rounded quads in sRGB-encoded premultiplied color;
// the film's frame loaded texel for texel from its Rgba16Uint texture at a whole-number scale;
// text and icons as premultiplied overlays. Nothing here changes a frame's codes: at one to one
// each pixel is one texel's 16-bit codes, which the 8-bit drawable then rounds to the nearest.

struct Globals {
    size: vec2f,
    pad: vec2f,
}

struct Quad {
    // x, y, width, height in device pixels.
    rect: vec4f,
    // Frame: texel origin x, y and the frame's extent. Overlay: texel origin x, y.
    uv: vec4f,
    // Premultiplied, sRGB-encoded.
    color: vec4f,
    radius: f32,
    // 0 solid, 1 frame, 2 overlay.
    kind: u32,
    // Pixels a texel (frame, down <= 1) or texels a pixel (frame, down > 1).
    up: u32,
    down: u32,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var<storage, read> quads: array<Quad>;
@group(0) @binding(2) var frame: texture_2d<u32>;
@group(0) @binding(3) var overlay: texture_2d<f32>;

struct Varying {
    @builtin(position) position: vec4f,
    @location(0) local: vec2f,
    @location(1) @interpolate(flat) index: u32,
}

@vertex
fn vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> Varying {
    let q = quads[i];
    let corner = vec2f(f32(v & 1u), f32((v >> 1u) & 1u));
    let local = corner * q.rect.zw;
    let px = q.rect.xy + local;
    let ndc = vec2f(px.x / globals.size.x * 2.0 - 1.0, 1.0 - px.y / globals.size.y * 2.0);
    return Varying(vec4f(ndc, 0.0, 1.0), local, i);
}

// Coverage of a rounded rectangle at a fragment: 1 inside, a one-pixel ramp at the edge. A
// whole pixel of an integer-aligned rectangle is exactly 1.
fn rounded(local: vec2f, size: vec2f, radius: f32) -> f32 {
    let half = size * 0.5;
    let r = min(radius, min(half.x, half.y));
    let p = abs(local - half) - (half - vec2f(r));
    let d = length(max(p, vec2f(0.0))) + min(max(p.x, p.y), 0.0) - r;
    return clamp(0.5 - d, 0.0, 1.0);
}

@fragment
fn fs(in: Varying) -> @location(0) vec4f {
    let q = quads[in.index];
    let pixel = vec2i(floor(in.local));
    var color = q.color;
    if q.kind == 1u {
        let origin = vec2i(q.uv.xy);
        let extent = vec2i(q.uv.zw);
        if q.down <= 1u {
            let texel = origin + pixel / vec2i(i32(q.up));
            let c = textureLoad(frame, texel, 0);
            color = vec4f(vec3f(c.rgb) / 65535.0, 1.0);
        } else {
            let n = i32(q.down);
            let base = origin + pixel * n;
            var sum = vec3f(0.0);
            var count = 0.0;
            for (var y = 0; y < n; y++) {
                for (var x = 0; x < n; x++) {
                    let t = base + vec2i(x, y);
                    if t.x < origin.x + extent.x && t.y < origin.y + extent.y {
                        sum += vec3f(textureLoad(frame, t, 0).rgb);
                        count += 1.0;
                    }
                }
            }
            color = vec4f(sum / (65535.0 * max(count, 1.0)), 1.0);
        }
    } else if q.kind == 2u {
        color = textureLoad(overlay, vec2i(q.uv.xy) + pixel, 0);
    }
    return color * rounded(in.local, q.rect.zw, q.radius);
}
