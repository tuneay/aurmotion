# inkbox.py <video> <first-frame> <count> [threshold]: per frame, the ink bounding box at 1920x1080
# (gray; ink = farther than threshold from the frame's corner value), and per-row ink spans.
import subprocess, sys
src, first, count = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
thr = int(sys.argv[4]) if len(sys.argv) > 4 else 100
W, H = 1920, 1080
cmd = ["ffmpeg", "-v", "error", "-i", src, "-vf", f"select='between(n\\,{first}\\,{first+count-1})',scale={W}:{H}",
       "-fps_mode", "passthrough", "-f", "rawvideo", "-pix_fmt", "gray", "-"]
p = subprocess.Popen(cmd, stdout=subprocess.PIPE)
n = first
while True:
    buf = p.stdout.read(W * H)
    if len(buf) < W * H:
        break
    bg = buf[0]
    xs0, xs1, ys0, ys1 = W, -1, H, -1
    rows = []
    for y in range(0, H):
        row = buf[y * W:(y + 1) * W]
        l = -1; r = -1
        for x in range(0, W, 1):
            if abs(row[x] - bg) > thr:
                l = x; break
        if l < 0:
            continue
        for x in range(W - 1, -1, -1):
            if abs(row[x] - bg) > thr:
                r = x; break
        rows.append((y, l, r))
        xs0 = min(xs0, l); xs1 = max(xs1, r); ys0 = min(ys0, y); ys1 = max(ys1, y)
    if xs1 < 0:
        print(n, "empty"); n += 1; continue
    # split rows into bands (lines) by gaps > 6 px
    bands = []
    for y, l, r in rows:
        if bands and y - bands[-1][1] <= 6:
            b = bands[-1]; bands[-1] = (b[0], y, min(b[2], l), max(b[3], r))
        else:
            bands.append((y, y, l, r))
    print(n, f"box x {xs0}-{xs1} y {ys0}-{ys1}", " | ".join(f"y{a}-{b} x{c}-{d} cx{(c+d)/2:.1f}" for a, b, c, d in bands))
    n += 1
