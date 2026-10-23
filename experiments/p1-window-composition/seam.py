#!/usr/bin/env python3
"""Counts magenta pixels per frame of a screen recording. Needs ffmpeg on PATH.

Magenta is the window background and nothing else in the spike draws it, so a frame
with magenta inside the window shows a gap between the canvas and the web panel.

Usage: python3 -I seam.py recording.mov [out_dir] [max_y]
max_y: ignore pixels at or below this row, e.g. the Dock (its icons can be pink).
Writes one CSV row per frame (time, magenta pixel count, bounding box) and saves
the worst frames as PNG for a visual check.
"""

import csv
import re
import subprocess
import sys
from pathlib import Path

# colorkey similarity: H.264 4:2:0 smears a thin magenta line into its neighbours.
SIMILARITY = "0.30"


def run(cmd):
    return subprocess.run(cmd, check=True, capture_output=True, text=True)


def main(video, out_dir, max_y=None):
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    meta = out / "signalstats.txt"
    pre = f"crop=iw:{max_y}:0:0," if max_y else ""
    crop = (
        f"{pre}format=rgba,colorkey=0xFF00FF:{SIMILARITY}:0,alphaextract,negate,"
        f"signalstats,metadata=print:file={meta}"
    )
    run(["ffmpeg", "-hide_banner", "-nostats", "-y", "-i", video, "-vf", crop, "-f", "null", "-"])
    bbox_log = run(
        [
            "ffmpeg", "-hide_banner", "-nostats", "-i", video, "-vf",
            f"{pre}format=rgba,colorkey=0xFF00FF:{SIMILARITY}:0,alphaextract,negate,cropdetect=limit=128:round=1:reset=1",
            "-f", "null", "-",
        ]
    ).stderr

    probe = run(
        ["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
         "stream=width,height,avg_frame_rate", "-of", "csv=p=0", video]
    ).stdout.strip().split(",")
    width, height = int(probe[0]), int(probe[1])

    frames, current = [], {}
    for line in meta.read_text().splitlines():
        if line.startswith("frame:"):
            if current:
                frames.append(current)
            t = re.search(r"pts_time:([\d.]+)", line)
            current = {"t": float(t.group(1)) if t else 0.0}
        elif "lavfi.signalstats.YAVG" in line:
            current["yavg"] = float(line.split("=")[1])
        elif "lavfi.signalstats.YMAX" in line:
            current["ymax"] = float(line.split("=")[1])
    if current:
        frames.append(current)

    boxes = re.findall(r"x1:(\d+) x2:(\d+) y1:(\d+) y2:(\d+).*?t:([\d.]+)", bbox_log)
    box_at = {round(float(t), 3): (int(x1), int(x2), int(y1), int(y2)) for x1, x2, y1, y2, t in boxes}

    rows = []
    for f in frames:
        pixels = round(f.get("yavg", 0) / 255 * width * height)
        has = f.get("ymax", 0) >= 128
        rows.append((f["t"], pixels if has else 0, box_at.get(round(f["t"], 3)) if has else None))

    with open(out / "frames.csv", "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["t", "magenta_px", "x1", "x2", "y1", "y2"])
        for t, px, box in rows:
            w.writerow([f"{t:.3f}", px, *(box or ("", "", "", ""))])

    hit = [r for r in rows if r[1] > 0]
    print(f"{video}: {width}x{height}, frames={len(rows)}, frames with magenta={len(hit)}")
    for t, px, box in sorted(hit, key=lambda r: -r[1])[:8]:
        print(f"  t={t:.3f}s magenta_px={px} bbox={box}")
        run(["ffmpeg", "-hide_banner", "-y", "-ss", f"{t:.3f}", "-i", video, "-frames:v", "1",
             str(out / f"frame-{t:08.3f}.png")])


if __name__ == "__main__":
    main(
        sys.argv[1],
        sys.argv[2] if len(sys.argv) > 2 else "seam-out",
        int(sys.argv[3]) if len(sys.argv) > 3 else None,
    )
