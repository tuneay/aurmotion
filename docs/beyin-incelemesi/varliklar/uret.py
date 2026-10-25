"""The vector assets of the designer's film: a strip of the proof film's 240 frames, the 22 frames
the edit changed (121-142, apps/site/src/content/proof.ts), and the simge's three parts drawn from
ADR 0023's geometry (circle, stem, sparkle), each a plain filled path that mark@1 can draw."""
import os
import sys

out = sys.argv[1]
os.makedirs(out, exist_ok=True)

FRAMES, PITCH, BAR, H = 240, 6, 4, 160
CHANGED = range(121, 143)


def bars(indices):
    return "".join(f"M{i * PITCH} 0H{i * PITCH + BAR}V{H}H{i * PITCH}Z" for i in indices)


def svg(view, body, note):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view}">\n'
        f"<title>{note}</title>\n{body}\n</svg>\n"
    )


W = (FRAMES - 1) * PITCH + BAR
# One-second ticks (every 24 frames at 24 fps) above and below the strip, symmetric so the
# strip's bounds keep the bars' centre and the segment stays registered on them.
TICK, GAP = 12, 10
ticks = "".join(
    f"M{i * PITCH} {-GAP - TICK}H{i * PITCH + BAR}V{-GAP}H{i * PITCH}Z"
    f"M{i * PITCH} {H + GAP}H{i * PITCH + BAR}V{H + GAP + TICK}H{i * PITCH}Z"
    for i in range(0, FRAMES, 24)
)
files = {
    "strip.svg": svg(
        f"0 {-GAP - TICK} {W} {H + 2 * (GAP + TICK)}",
        f'<path d="{bars(range(FRAMES))}{ticks}" fill="#000"/>',
        "240 frames of the proof film, one bar each (pitch 6, bar 4, height 160 at scale 1); a tick every 24 frames, one second",
    ),
    "segment.svg": svg(
        f"0 0 {W} {H}",
        f'<path d="{bars(CHANGED)}" fill="#000"/>',
        "The 22 frames the edit changed (121-142), on the strip's own grid",
    ),
}

# ADR 0023, in its 96-unit x-height: circle centre (47.4, 48) r 48.6; stem x 72-102, y 0-96;
# sparkle centre (43, 48), arm 21.5, cubic edges with controls 0.45 of the way to the centre.
r, cx, cy = 48.6, 47.4, 48.0
k = 0.5522847498  # the cubic circle constant
circle = (
    f"M{cx} {cy - r}C{cx + k * r} {cy - r} {cx + r} {cy - k * r} {cx + r} {cy}"
    f"C{cx + r} {cy + k * r} {cx + k * r} {cy + r} {cx} {cy + r}"
    f"C{cx - k * r} {cy + r} {cx - r} {cy + k * r} {cx - r} {cy}"
    f"C{cx - r} {cy - k * r} {cx - k * r} {cy - r} {cx} {cy - r}Z"
)
sx, sy, a, c = 43.0, 48.0, 21.5, 0.45
sparkle = (
    f"M{sx} {sy - a}C{sx} {sy - a * c} {sx + a * c} {sy} {sx + a} {sy}"
    f"C{sx + a * c} {sy} {sx} {sy + a * c} {sx} {sy + a}"
    f"C{sx} {sy + a * c} {sx - a * c} {sy} {sx - a} {sy}"
    f"C{sx - a * c} {sy} {sx} {sy - a * c} {sx} {sy - a}Z"
)
files["simge-daire.svg"] = svg(
    "-2 -1 106 98", f'<path d="{circle}" fill="#000"/>', "ADR 0023 simge: the circle"
)
files["simge-govde.svg"] = svg(
    "-2 -1 106 98", '<path d="M72 0H102V96H72Z" fill="#000"/>', "ADR 0023 simge: the stem"
)
files["simge-parilti.svg"] = svg(
    "-2 -1 106 98", f'<path d="{sparkle}" fill="#000"/>', "ADR 0023 simge: the sparkle"
)

for name, text in files.items():
    with open(os.path.join(out, name), "w") as f:
        f.write(text)
    print(name, len(text))
