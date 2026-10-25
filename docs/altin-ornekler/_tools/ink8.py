# ink8.py <video> <first> <count>: per frame at 960x540, dark ink (luma < 90) bands and the coral
# (r > 170, g < 150, b < 140, r - b > 60) pixel count and box: 0008's text and its spark/cloud.
import subprocess, sys
src, first, count = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
W, H = 960, 540
cmd = ["ffmpeg", "-v", "error", "-i", src, "-vf", f"select='between(n\\,{first}\\,{first+count-1})',scale={W}:{H}",
       "-fps_mode", "passthrough", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]
p = subprocess.Popen(cmd, stdout=subprocess.PIPE)
n = first
while True:
    buf = p.stdout.read(W * H * 3)
    if len(buf) < W * H * 3:
        break
    rows = []; coral = 0; cb = [W, -1, H, -1]; inkmin = 255
    for y in range(H):
        l = r = -1
        o = y * W * 3
        for x in range(W):
            R, G, B = buf[o + 3 * x], buf[o + 3 * x + 1], buf[o + 3 * x + 2]
            lum = (299 * R + 587 * G + 114 * B) // 1000
            if lum < 90:
                if l < 0: l = x
                r = x
                inkmin = min(inkmin, lum)
            if R > 170 and G < 150 and B < 140 and R - B > 60:
                coral += 1; cb = [min(cb[0], x), max(cb[1], x), min(cb[2], y), max(cb[3], y)]
        if l >= 0:
            rows.append((y, l, r))
    bands = []
    for y, l, r in rows:
        if bands and y - bands[-1][1] <= 3:
            b = bands[-1]; bands[-1] = (b[0], y, min(b[2], l), max(b[3], r))
        else:
            bands.append((y, y, l, r))
    t = n / 24
    cs = f"coral {coral} box x{cb[0]}-{cb[1]} y{cb[2]}-{cb[3]}" if coral else "coral 0"
    print(f"{n} {t:.3f}s ink[{' | '.join(f'y{a}-{b} x{c}-{d}' for a,b,c,d in bands if b-a>=2)}] {cs}")
    n += 1
