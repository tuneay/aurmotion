#!/usr/bin/env python3
"""Draws the aurmotion wordmark as outlines and writes it with the Anahtar mark (ADR 0023).

Usage: python3 -I docs/marka/_tools/kelime_isareti.py
Needs fontTools (fonts/_tools/requirements.txt) and Hanken Grotesk from fonts/_tools/fetch.py.

The outlines come from Hanken Grotesk at weight 700 with the font's own kerning, tracked by
-0.035 em, then spaced by hand (SPACING below). The output is deterministic: same font, same SVG.
"""
import hashlib
import json
from pathlib import Path

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

REPO = Path(__file__).resolve().parents[3]
OUT = REPO / "docs" / "marka"
FONT = REPO / "fonts" / "hanken-grotesk" / "HankenGrotesk[wght].ttf"

WORD = "aurmotion"
WEIGHT = 700
TRACKING = -0.035  # em, ADR 0023
# Hand spacing in font units (1000 per em), added after kerning and tracking. Each pair is set by
# eye against the optical gap between the strokes, not the advance widths:
SPACING = {
    ("a", "u"): 0,
    ("u", "r"): 0,
    # r's arm leaves open space under it; m's stem would otherwise read as a gap.
    ("r", "m"): -18,
    ("m", "o"): 0,
    # The round o against t's crossbar sits loose at text sizes.
    ("o", "t"): -6,
    # t's crossbar reaches toward i; without this the pair clumps.
    ("t", "i"): 10,
    ("i", "o"): 0,
    ("o", "n"): 0,
}

# The Anahtar mark (docs/marka/simge.svg): 96-unit x-height grid, stem 30 units wide.
MARK_GRID = 96
MARK_STEM = 30
MARK_HEIGHT_EM = 0.76  # ADR 0023: mark height 0.76 em, its base on the baseline
INK = "#0a0a0a"
INK_ON_BLACK = "#fafafa"
BLACK = "#020202"


def font_hash():
    manifest = json.loads((REPO / "fonts" / "manifest.json").read_text(encoding="utf-8"))
    family = next(f for f in manifest["families"] if f["id"] == "hanken-grotesk")
    want = next(e["sha256"] for e in family["files"] if e["path"].endswith("HankenGrotesk[wght].ttf"))
    got = hashlib.sha256(FONT.read_bytes()).hexdigest()
    if got != want:
        raise SystemExit(f"{FONT}: SHA-256 {got} is not the manifest's {want}")


def kerning(font, names):
    """Pair adjustments of the font's kern feature for consecutive glyphs (PairPos only)."""
    gpos = font["GPOS"].table
    indices = sorted(
        {
            i
            for record in gpos.FeatureList.FeatureRecord
            if record.FeatureTag == "kern"
            for i in record.Feature.LookupListIndex
        }
    )
    pairs = {}
    for index in indices:
        lookup = gpos.LookupList.Lookup[index]
        for sub in lookup.SubTable:
            if lookup.LookupType == 9:
                sub = sub.ExtSubTable
            if not hasattr(sub, "PairSet") and not hasattr(sub, "Class1Record"):
                continue
            covered = sub.Coverage.glyphs
            for first, second in zip(names, names[1:]):
                if first not in covered:
                    continue
                value = None
                if sub.Format == 1:
                    for record in sub.PairSet[covered.index(first)].PairValueRecord:
                        if record.SecondGlyph == second:
                            value = record.Value1
                else:
                    c1 = sub.ClassDef1.classDefs.get(first, 0) if sub.ClassDef1 else 0
                    c2 = sub.ClassDef2.classDefs.get(second, 0) if sub.ClassDef2 else 0
                    value = sub.Class1Record[c1].Class2Record[c2].Value1
                if value is not None and getattr(value, "XAdvance", 0):
                    pairs[(first, second)] = pairs.get((first, second), 0) + value.XAdvance
    return pairs


def fmt(n):
    text = f"{n:.2f}".rstrip("0").rstrip(".")
    return "0" if text == "-0" else text


def wordmark():
    """The word's outline as one SVG path in font units (y down, baseline at 0) and its bounds."""
    font = instantiateVariableFont(TTFont(FONT), {"wght": WEIGHT})
    upm = font["head"].unitsPerEm
    glyphs = font.getGlyphSet()
    cmap = font.getBestCmap()
    names = [cmap[ord(c)] for c in WORD]
    kern = kerning(font, names)
    track = TRACKING * upm
    svg = SVGPathPen(glyphs, fmt)
    bounds = BoundsPen(glyphs)
    x = 0.0
    for i, name in enumerate(names):
        # y flips: fonts draw up from the baseline, SVG draws down.
        glyphs[name].draw(TransformPen(svg, (1, 0, 0, -1, x, 0)))
        glyphs[name].draw(TransformPen(bounds, (1, 0, 0, -1, x, 0)))
        x += font["hmtx"][name][0]
        if i + 1 < len(names):
            pair = (WORD[i], WORD[i + 1])
            x += kern.get((name, names[i + 1]), 0) + track + SPACING[pair]
    return svg.getCommands(), bounds.bounds, upm


def mark(scale, x, baseline):
    """The Anahtar mark's main drawing (docs/marka/simge.svg), its x-height base on `baseline`."""
    top = baseline - MARK_GRID * scale

    def p(u, v):
        return f"{fmt(x + u * scale)} {fmt(top + v * scale)}"

    r = 48.6 * scale
    sparkle = (
        f"M{p(43, 26.5)}C{p(43, 38.33)} {p(52.67, 48)} {p(64.5, 48)}"
        f"C{p(52.67, 48)} {p(43, 57.67)} {p(43, 69.5)}"
        f"C{p(43, 57.67)} {p(33.33, 48)} {p(21.5, 48)}"
        f"C{p(33.33, 48)} {p(43, 38.33)} {p(43, 26.5)}Z"
    )
    cx, cy = x + 47.4 * scale, top + 48 * scale
    # Clockwise like the stem: under the nonzero rule, opposite windings would cut a hole
    # where the two overlap.
    circle = (
        f"M{fmt(cx - r)} {fmt(cy)}a{fmt(r)} {fmt(r)} 0 1 1 {fmt(2 * r)} 0"
        f"a{fmt(r)} {fmt(r)} 0 1 1 {fmt(-2 * r)} 0Z"
    )
    stem = f"M{p(72, 0)}H{fmt(x + 102 * scale)}V{fmt(baseline)}H{fmt(x + 72 * scale)}Z"
    notch = f"M{p(69.11, 4.52)}A{fmt(2 * scale)} {fmt(2 * scale)} 0 0 0 {p(72, 2.73)}L{p(72, 6.49)}Z"
    notch += f"M{p(69.11, 91.48)}A{fmt(2 * scale)} {fmt(2 * scale)} 0 0 1 {p(72, 93.27)}L{p(72, 89.51)}Z"
    stroke = fmt(1.6 * scale)
    return circle + stem + notch, sparkle, stroke, x + 102 * scale


def svg(width, height, body, comment, background=None):
    bg = f'<rect width="{fmt(width)}" height="{fmt(height)}" fill="{background}"/>' if background else ""
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {fmt(width)} {fmt(height)}" '
        f'width="{fmt(width / 10)}" height="{fmt(height / 10)}">\n<!-- {comment} -->\n{bg}{body}\n</svg>\n'
    )


def main():
    font_hash()
    word, (x0, y0, x1, y1), upm = wordmark()
    scale = MARK_HEIGHT_EM * upm / MARK_GRID
    space = MARK_STEM * scale  # ADR 0023: the gap and the clear space are one stem width

    # Wordmark alone: the clear space around the ink.
    w, h = (x1 - x0) + 2 * space, (y1 - y0) + 2 * space
    body = f'<path transform="translate({fmt(space - x0)} {fmt(space - y0)})" fill="{INK}" d="{word}"/>'
    (OUT / "kelime-isareti.svg").write_text(
        svg(w, h, body, "aurmotion kelime işareti: Hanken Grotesk 700, -0,035 em, elle aralık; ADR 0023."),
        encoding="utf-8",
    )

    # Horizontal lockup: mark, one stem of gap, word; both on the baseline.
    top = min(y0, -MARK_GRID * scale)
    ink, sparkle, stroke, mark_right = mark(scale, 0, 0)
    word_x = mark_right + space - x0
    right = word_x + x1
    w, h = right + 2 * space, (y1 - top) + 2 * space
    for name, color, background, note in (
        ("kilit-yatay.svg", INK, None, "yatay kilit düzeni"),
        ("kilit-yatay-ters.svg", INK_ON_BLACK, BLACK, "yatay kilit düzeni, siyah zemin"),
    ):
        body = (
            f'<g transform="translate({fmt(space)} {fmt(space - top)})">'
            f'<defs><mask id="s" maskUnits="userSpaceOnUse" x="{fmt(-space)}" y="{fmt(top - space)}" '
            f'width="{fmt(w)}" height="{fmt(h)}">'
            f'<rect x="{fmt(-space)}" y="{fmt(top - space)}" width="{fmt(w)}" height="{fmt(h)}" fill="#fff"/>'
            f'<path d="{sparkle}" fill="#000" stroke="#000" stroke-width="{stroke}" stroke-linejoin="round"/>'
            f"</mask></defs>"
            f'<path mask="url(#s)" fill="{color}" d="{ink}"/>'
            f'<path transform="translate({fmt(word_x)} 0)" fill="{color}" d="{word}"/></g>'
        )
        (OUT / name).write_text(svg(w, h, body, f"aurmotion {note}; ADR 0023.", background), encoding="utf-8")


if __name__ == "__main__":
    main()
