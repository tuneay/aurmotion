#!/usr/bin/env bash
# The viewer's measurement runs (docs/a2.6-goruntuleyici-raporu.md §3), on the release binary.
# Usage: apps/desktop/measure/run.sh <play|scrub|seam|exit|idle> <out dir> <document> [asset…]
#   play   8 s of playback after a 2 s hold; the resident size is sampled every half second.
#   scrub  4 s of synthetic scrubs: a virtual pointer event a tick, uniformly in the last frame.
#   seam   8 s of programmatic resizing with a magenta window ground and a black backdrop,
#          recorded with screencapture over the window's largest extent; seam.py counts magenta.
#   exit   the two ways out: the script's quit, and closing the window as a person does.
#   idle   12 s idle, one edit, 5 s for its proof, 10 s idle (findings G5): the link pauses, the engine's
#          replies wake it; the analyzer reports the CPU of each idle stage. A package as the
#          document times its saves too.
# Each run writes <out dir>/<mode>-<document>.jsonl and the analyzer's summary beside it.
# Every launch must end with status 0, no new crash report, and a teardown event: the shell,
# the child windows and the backdrop released on the main thread while AppKit still runs, so
# no thread-local destructor drops an AppKit object at exit.
set -euo pipefail
cd "$(dirname "$0")/../../.."
mode=$1; out=$2; doc=$3; shift 3
name=$(basename "$doc" .json)
name=${name%.aurmotion}
bin=target/release/atelier-desktop
[[ -n "${CARGO_TARGET_DIR:-}" ]] && bin="$CARGO_TARGET_DIR/release/atelier-desktop"
mkdir -p "$out"
log="$out/$mode-$name.jsonl"
case "$mode" in
  play) run="wait:2,play:8,quit" ;;
  scrub) run="wait:2,scrub:4,quit" ;;
  seam) run="wait:3,stress:8,wait:1,quit" ;;
  exit) run="wait:1,quit" ;;
  idle) run="wait:3,idle:12,edit,idle:5,idle:10,quit" ;;
  *) echo "usage: $0 <play|scrub|seam|exit|idle> <out dir> <document> [asset…]" >&2; exit 2 ;;
esac
reports="$HOME/Library/Logs/DiagnosticReports"
# Checks how a launch ended: its status, a crash report newer than the marker, the teardown.
ended() {
  local status=$1 marker=$2 log=$3 crash
  crash=$(find "$reports" -maxdepth 1 -name 'atelier-desktop-*.ips' -newer "$marker" 2>/dev/null || true)
  if [[ "$status" -ne 0 && -z "$crash" ]]; then
    # The crash reporter writes a moment after the process ends.
    sleep 3
    crash=$(find "$reports" -maxdepth 1 -name 'atelier-desktop-*.ips' -newer "$marker" 2>/dev/null || true)
  fi
  local teardown
  teardown=$(grep -c '"k":"teardown","shell":true' "$log" || true)
  echo "exit status $status, crash reports: ${crash:-none}, teardown events: $teardown"
  [[ "$status" -eq 0 && -z "$crash" && "$teardown" -eq 1 ]]
}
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
marker="$out/$mode-$name.start"
touch "$marker"
env ATELIER_DESKTOP_LOG="$log" ATELIER_DESKTOP_RUN="$run" ${ATELIER_DESKTOP_SEAM_MODE:+ATELIER_DESKTOP_SEAM=1} \
  "$bin" "$doc" "$@" >"$out/$mode-$name.out" 2>&1 &
app=$!
rss=0
while kill -0 "$app" 2>/dev/null; do
  now=$(ps -o rss= -p "$app" 2>/dev/null | tr -d ' ' || echo 0)
  [[ -n "$now" && "$now" -gt "$rss" ]] && rss=$now
  sleep 0.5
done
status=0
wait "$app" || status=$?
echo "max rss ${rss} KB" | tee "$out/$mode-$name.rss"
failed=0
ended "$status" "$marker" "$log" || failed=1
if [[ "$mode" == exit ]]; then
  # The person's way out: the window closes, the app exits with its last window.
  close="$out/close-$name.jsonl"
  touch "$marker"
  status=0
  env ATELIER_DESKTOP_LOG="$close" ATELIER_DESKTOP_RUN=wait:1,close "$bin" "$doc" "$@" \
    >"$out/close-$name.out" 2>&1 || status=$?
  ended "$status" "$marker" "$close" || failed=1
  exit "$failed"
fi
if [[ "$mode" == seam ]]; then
  wait "$recorder" || true
  # Its own file: the analyzer's summary below is seam-<document>.txt.
  python3 -I experiments/p1-window-composition/seam.py "$out/seam-$name.mov" "$out/seam-$name" | tee "$out/seam-$name.count.txt"
fi
python3 -I apps/desktop/measure/analyze.py "$log" | tee "$out/$mode-$name.txt"
exit "$failed"
