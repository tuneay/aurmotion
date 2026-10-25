# events.py <ink dump> <fps> <cut frames...>: per shot (cut to cut), glyph arrivals (frames whose
# ink width grows), the line's travel (ink centre) and the frames it moves, in ms from the cut.
import re, sys
path, fps = sys.argv[1], float(sys.argv[2]); cuts = [int(c) for c in sys.argv[3:]]
rows = {}
for line in open(path):
    parts = line.split()
    n = int(parts[0])
    if parts[1] == "empty":
        rows[n] = None; continue
    bands = re.findall(r"y(\d+)-(\d+) x(\d+)-(\d+) cx([\d.]+)", line)
    rows[n] = [tuple(float(v) for v in b) for b in bands]
ms = lambda f: round(f * 1000 / fps)
for a, b in zip(cuts, cuts[1:]):
    print(f"shot {a}–{b} ({ms(b - a)} ms)")
    arrivals = []; moves = []
    prev = None
    for n in range(a, b):
        r = rows.get(n)
        if not r: prev = None; continue
        w = sum(x1 - x0 for _, _, x0, x1, _ in r)
        cx = r[0][4]; y0 = r[0][0]
        if prev is not None:
            pw, pcx, py0, pnb = prev
            if w - pw > 8 or len(r) > pnb:
                arrivals.append(n - a)
            elif abs(cx - pcx) > 0.6 or abs(y0 - py0) > 0.6:
                moves.append((n - a, round(cx - pcx, 1), round(y0 - py0, 1)))
        prev = (w, cx, y0, len(r))
    print("  arrivals (ms):", [ms(f) for f in arrivals])
    # group consecutive moving frames
    groups = []
    for f, dx, dy in moves:
        if groups and f - groups[-1][1] <= 1:
            g = groups[-1]; groups[-1] = (g[0], f, g[2] + dx, g[3] + dy, max(g[4], abs(dx), abs(dy)))
        else:
            groups.append((f, f, dx, dy, max(abs(dx), abs(dy))))
    for g in groups:
        print(f"  moves {ms(g[0]-1)}–{ms(g[1])} ms: dx {g[2]:.1f} dy {g[3]:.1f} px, fastest {g[4]:.1f} px/frame")
