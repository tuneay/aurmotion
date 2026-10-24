#!/usr/bin/env bash
# The viewer's measurement runs (docs/a2.6-goruntuleyici-raporu.md §3), on the release binary.
# Usage: apps/desktop/measure/run.sh <play|scrub|seam> <out dir> <document.json> [asset…]
#   play   8 s of playback after a 2 s hold; the resident size is sampled every half second.
#   scrub  4 s of synthetic scrubs: a virtual pointer event a tick, uniformly in the last frame.
#   seam   8 s of programmatic resizing with a magenta window ground and a black backdrop,
#          recorded with screencapture over the window's largest extent; seam.py counts magenta.
# Each run writes <out dir>/<mode>-<document>.jsonl and the analyzer's summary beside it.
set -euo pipefail
cd "$(dirname "$0")/../../.."
mode=$1; out=$2; doc=$3; shift 3
name=$(basename "$doc" .json)
bin=target/release/atelier-desktop
[[ -n "${CARGO_TARGET_DIR:-}" ]] && bin="$CARGO_TARGET_DIR/release/atelier-desktop"
mkdir -p "$out"
log="$out/$mode-$name.jsonl"
case "$mode" in
  play) run="wait:2,play:8,quit" ;;
  scrub) run="wait:2,scrub:4,quit" ;;
  seam) run="wait:3,stress:8,wait:1,quit" ;;
  *) echo "usage: $0 <play|scrub|seam> <out dir> <document.json> [asset…]" >&2; exit 2 ;;
esac
if [[ "$mode" == seam ]]; then
  # A first short run only to learn where the window is; the recording needs its region.
  ATELIER_DESKTOP_LOG="$out/where.jsonl" ATELIER_DESKTOP_RUN=wait:1,quit "$bin" "$doc" "$@" >/dev/null 2>&1
  region=$(python3 -I -c '
import json, sys
for line in open(sys.argv[1]):
    e = json.loads(line)
    if e["k"] == "install":
        x, y, w, h = e["frame"]; sx, sy, sw, sh = e["screen"]
        # Bottom-left origin to top-left; the stress run grows the width by 300 points.
        print(f"{int(x)},{int(sh - (y + h))},{int(w + 300)},{int(h)}")
' "$out/where.jsonl")
  echo "recording region $region"
  screencapture -x -V 13 -R "$region" "$out/seam-$name.mov" &
  recorder=$!
  sleep 0.5
fi
env ATELIER_DESKTOP_LOG="$log" ATELIER_DESKTOP_RUN="$run" ${ATELIER_DESKTOP_SEAM_MODE:+ATELIER_DESKTOP_SEAM=1} \
  "$bin" "$doc" "$@" >"$out/$mode-$name.out" 2>&1 &
app=$!
rss=0
while kill -0 "$app" 2>/dev/null; do
  now=$(ps -o rss= -p "$app" 2>/dev/null | tr -d ' ' || echo 0)
  [[ -n "$now" && "$now" -gt "$rss" ]] && rss=$now
  sleep 0.5
done
echo "max rss ${rss} KB" | tee "$out/$mode-$name.rss"
if [[ "$mode" == seam ]]; then
  wait "$recorder" || true
  python3 -I experiments/p1-window-composition/seam.py "$out/seam-$name.mov" "$out/seam-$name" | tee "$out/seam-$name.txt"
fi
python3 -I apps/desktop/measure/analyze.py "$log" | tee "$out/$mode-$name.txt"
