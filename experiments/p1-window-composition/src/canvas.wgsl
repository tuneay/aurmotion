// Full-screen triangle. The fragment shader draws the test pattern:
// - a 1 device-pixel green border, so a seam or a stale frame is visible at the edge,
// - a world-space grid moved by pan and pinch,
// - a white crosshair at the pointer, for input-to-photon checks,
// - an animated dark tint (the "animated clear colour").
// Nothing here is ever magenta: magenta is reserved for the window background,
// so any magenta pixel on screen is a gap in the composition.

struct Uniforms {
    size: vec2f,
    pointer: vec2f,
    pan: vec2f,
    time: f32,
    zoom: f32,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let px = pos.xy;
    if px.x < 1.0 || px.y < 1.0 || px.x > u.size.x - 1.0 || px.y > u.size.y - 1.0 {
        return vec4f(0.0, 1.0, 0.0, 1.0);
    }
    let d = abs(px - u.pointer);
    if (d.x < 1.0 && d.y < 24.0) || (d.y < 1.0 && d.x < 24.0) {
        return vec4f(1.0, 1.0, 1.0, 1.0);
    }
    let world = (px - u.pan) / u.zoom;
    let cell = abs(fract(world / 64.0 + 0.5) - 0.5) * 64.0 * u.zoom;
    let on_line = min(cell.x, cell.y) < 1.0;
    let tint = 0.5 + 0.5 * vec3f(sin(u.time * 0.9), sin(u.time * 1.3 + 2.0), sin(u.time * 1.7 + 4.0));
    let bg = mix(vec3f(0.08, 0.09, 0.11), tint * 0.35, 0.6);
    return vec4f(select(bg, bg + vec3f(0.12), on_line), 1.0);
}
