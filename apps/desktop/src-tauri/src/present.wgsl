// The presenter's one pipeline (ADR 0068, ADR 0072): rounded quads in sRGB-encoded premultiplied
// color; the film's frame from its Rgba16Uint texture, texel for texel at a whole-number scale
// up and averaged by area in linear light at any other; text and icons as premultiplied
// overlays; and the timeline's and the canvas's own
// marks: the Kutup gradient interpolated in Oklab as the panels' CSS interpolates it, the
// popover shadow, the entry curve's segments, keyframe diamonds, the checker ground and an icon
// filled with the gradient. Nothing here changes a frame's codes: at one to one each pixel is
// one texel's 16-bit codes, which the 8-bit drawable then rounds to the nearest.

struct Globals {
    size: vec2f,
    pad: vec2f,
}

struct Quad {
    // x, y, width, height in device pixels.
    rect: vec4f,
    // Frame: texel origin x, y and the frame's extent. Overlay: texel origin x, y. Gradient and
    // gradient icon: the line the gradient runs along, from xy to zw. Shadow: sigma in x.
    // Checker: the cell side in x, the pattern's origin in yz.
    uv: vec4f,
    // Premultiplied, sRGB-encoded; gradients: the start in Oklab and its alpha.
    color: vec4f,
    // Solid: a ring's width in x (0: filled). Gradients: the end in Oklab and its alpha. Shadow:
    // the casting box x, y, w, h. Segment: its two ends. Checker: the second color.
    extra: vec4f,
    // Corner radius in device pixels; a segment's half width; a diamond's half diagonal.
    radius: f32,
    // 0 solid, 1 frame, 2 overlay, 3 gradient, 4 shadow, 5 segment, 6 diamond, 7 checker,
    // 8 gradient icon.
    kind: u32,
    // Frame: pixels a texel at a whole-number scale up; 0 averages, texels a pixel in extra.xy.
    up: u32,
    // Frame: texels a pixel at a whole-number scale down (for the record; extra.xy says it too).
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

// The sRGB transfer function, both ways (the frame's codes are sRGB, `RenderRecord::output`).
fn to_linear(c: vec3f) -> vec3f {
    return select(pow((c + vec3f(0.055)) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
}

fn to_srgb(l: vec3f) -> vec3f {
    return select(1.055 * pow(l, vec3f(1.0 / 2.4)) - vec3f(0.055), l * 12.92, l <= vec3f(0.0031308));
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

// Oklab to sRGB-encoded RGB (Björn Ottosson's matrices, as CSS Color 4 uses them).
fn oklab_to_srgb(lab: vec3f) -> vec3f {
    let l_ = lab.x + 0.3963377774 * lab.y + 0.2158037573 * lab.z;
    let m_ = lab.x - 0.1055613458 * lab.y - 0.0638541728 * lab.z;
    let s_ = lab.x - 0.0894841775 * lab.y - 1.2914855480 * lab.z;
    let lms = vec3f(l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    let linear = vec3f(
        4.0767416621 * lms.x - 3.3077115913 * lms.y + 0.2309699292 * lms.z,
        -1.2684380046 * lms.x + 2.6097574011 * lms.y - 0.3413193965 * lms.z,
        -0.0041960863 * lms.x - 0.7034186147 * lms.y + 1.7076147010 * lms.z,
    );
    let c = clamp(linear, vec3f(0.0), vec3f(1.0));
    let lo = c * 12.92;
    let hi = 1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3f(0.0031308));
}

// The gradient's premultiplied color at a point: Oklab interpolation along the line uv.xy→zw,
// clamped at its ends (CSS linear-gradient between two non-legacy colors).
fn gradient(q: Quad, point: vec2f) -> vec4f {
    let a = q.uv.xy;
    let d = q.uv.zw - a;
    let t = clamp(dot(point - a, d) / max(dot(d, d), 1e-6), 0.0, 1.0);
    let lab = mix(q.color.xyz, q.extra.xyz, t);
    let alpha = mix(q.color.w, q.extra.w, t);
    return vec4f(oklab_to_srgb(lab) * alpha, alpha);
}

// erf, Abramowitz and Stegun 7.1.27: enough for a shadow's ramp.
fn erf2(x: vec2f) -> vec2f {
    let s = sign(x);
    let a = abs(x);
    var r = 1.0 + (0.278393 + (0.230389 + 0.078108 * (a * a)) * a) * a;
    r = r * r;
    return s - s / (r * r);
}

// A rounded box blurred by a Gaussian of `sigma`, evaluated in x exactly and in y with four
// samples (Evan Wallace's closed form): the CSS box-shadow of the popover.
fn shadow_x(x: f32, y: f32, sigma: f32, corner: f32, half: vec2f) -> f32 {
    let delta = min(half.y - corner - abs(y), 0.0);
    let curved = half.x - corner + sqrt(max(0.0, corner * corner - delta * delta));
    let integral = 0.5 + 0.5 * erf2((x + vec2f(-curved, curved)) * (sqrt(0.5) / sigma));
    return integral.y - integral.x;
}

fn shadow(point: vec2f, box: vec4f, sigma: f32, corner: f32) -> f32 {
    let half = box.zw * 0.5;
    let p = point - (box.xy + half);
    let low = p.y - half.y;
    let high = p.y + half.y;
    let start = clamp(-3.0 * sigma, low, high);
    let end = clamp(3.0 * sigma, low, high);
    let step = (end - start) / 4.0;
    var y = start + step * 0.5;
    var value = 0.0;
    for (var i = 0; i < 4; i++) {
        let g = exp(-(y * y) / (2.0 * sigma * sigma)) / (sqrt(6.2831853) * sigma);
        value += shadow_x(p.x, p.y - y, sigma, min(corner, min(half.x, half.y)), half) * g * step;
        y += step;
    }
    return value;
}

@fragment
fn fs(in: Varying) -> @location(0) vec4f {
    let q = quads[in.index];
    let pixel = vec2i(floor(in.local));
    // The fragment's center in target pixels.
    let point = q.rect.xy + in.local;
    var color = q.color;
    if q.kind == 0u && q.extra.x > 0.0 {
        // A ring: the rounded rectangle less the one inset by the ring's width.
        let w = q.extra.x;
        let inner = rounded(in.local - vec2f(w), q.rect.zw - vec2f(2.0 * w), max(q.radius - w, 0.0));
        return color * max(rounded(in.local, q.rect.zw, q.radius) - inner, 0.0);
    }
    if q.kind == 1u {
        let origin = vec2i(q.uv.xy);
        let extent = vec2i(q.uv.zw);
        if q.up >= 1u {
            let texel = origin + pixel / vec2i(i32(q.up));
            let c = textureLoad(frame, texel, 0);
            color = vec4f(vec3f(c.rgb) / 65535.0, 1.0);
        } else {
            // The pixel's footprint in texels, [lo, hi); each texel weighs the area it covers.
            // At a whole number down the footprint is whole texels, each of weight one.
            let t = q.extra.xy;
            let lo = vec2f(pixel) * t;
            let hi = lo + t;
            let first = vec2i(floor(lo));
            let last = min(vec2i(ceil(hi)) - vec2i(1), extent - vec2i(1));
            var sum = vec3f(0.0);
            var weight = 0.0;
            for (var y = first.y; y <= last.y; y++) {
                let wy = min(hi.y, f32(y + 1)) - max(lo.y, f32(y));
                for (var x = first.x; x <= last.x; x++) {
                    let wx = min(hi.x, f32(x + 1)) - max(lo.x, f32(x));
                    let c = vec3f(textureLoad(frame, origin + vec2i(x, y), 0).rgb) / 65535.0;
                    sum += to_linear(c) * (wx * wy);
                    weight += wx * wy;
                }
            }
            color = vec4f(to_srgb(sum / max(weight, 1e-6)), 1.0);
        }
    } else if q.kind == 2u {
        color = textureLoad(overlay, vec2i(q.uv.xy) + pixel, 0);
    } else if q.kind == 3u {
        color = gradient(q, point);
    } else if q.kind == 4u {
        // A sigma of zero is a crisp box: the hairline ring of the popover shadow.
        if q.uv.x <= 0.0 {
            let local = point - q.extra.xy;
            return q.color * rounded(local, q.extra.zw, q.radius);
        }
        return q.color * shadow(point, q.extra, q.uv.x, q.radius);
    } else if q.kind == 5u {
        let a = q.extra.xy;
        let b = q.extra.zw;
        let ab = b - a;
        let h = clamp(dot(point - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
        let d = length(point - a - ab * h) - q.radius;
        return q.color * clamp(0.5 - d, 0.0, 1.0);
    } else if q.kind == 6u {
        let p = abs(in.local - q.rect.zw * 0.5);
        let d = (p.x + p.y - q.radius) * 0.70710678;
        return q.color * clamp(0.5 - d, 0.0, 1.0);
    } else if q.kind == 7u {
        let cell = vec2i(floor((point - q.uv.yz) / q.uv.x));
        if ((cell.x + cell.y) & 1) == 1 {
            color = q.extra;
        }
    } else if q.kind == 8u {
        let mask = textureLoad(overlay, pixel, 0).a;
        return gradient(q, point) * mask;
    }
    return color * rounded(in.local, q.rect.zw, q.radius);
}
