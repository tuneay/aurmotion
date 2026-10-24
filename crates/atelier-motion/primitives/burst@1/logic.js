function number(props, name) {
    const p = props[name];
    if (p !== undefined && "px" in p)
        return p.px;
    if (p !== undefined && "milli" in p)
        return p.milli;
    if (p !== undefined && "int" in p)
        return p.int;
    throw new TypeError(`burst@1: ${name} is not a number`);
}
export function evaluate(input) {
    const { props, slots } = input;
    const count = number(props, "count");
    const radius = number(props, "radius");
    const length = number(props, "length");
    const half = number(props, "width") / 2;
    const jitter = number(props, "jitter") / 1000;
    const [x, y] = [number(props, "x"), number(props, "y")];
    // Without an enter motion the rays are full; with one they grow on its curve.
    const grow = slots["enter"]?.progress ?? 1;
    const fade = slots["exit"]?.progress ?? 0;
    const step = (2 * Math.PI) / count;
    const paths = [];
    for (let i = 0; i < count; i++) {
        // Two draws per ray, in ray order: the same rays on every frame.
        const turn = (Math.random() - 0.5) * jitter;
        const reach = 1 - jitter * Math.random();
        if (grow <= 0)
            continue;
        const angle = (i + turn) * step;
        const [c, s] = [Math.cos(angle), Math.sin(angle)];
        const near = radius;
        const far = radius + length * reach * grow;
        // A rectangle from near to far along the ray, `width` across, around (x, y).
        const corner = (r, side) => [
            x + c * r - s * side,
            y + s * r + c * side,
        ];
        const segs = [
            { move: corner(near, -half) },
            { line: corner(far, -half) },
            { line: corner(far, half) },
            { line: corner(near, half) },
            "close",
        ];
        paths.push({ rule: "non_zero", segs });
    }
    return {
        rays: { ink: "color", paths },
        opacity: Math.min(1, Math.max(0, 1 - fade)),
    };
}
