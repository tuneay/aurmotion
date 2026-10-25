#!/usr/bin/env bash
# Cuts the site's placeholder films from the reference library (references/, ADR 0014) into
# public/films/: short, muted H.264 loops plus a poster frame for each slot in
# src/content/films.ts. The hero reel keeps its sound.
#
# These are other studios' films. They stand in only until aurmotion renders its own, live only
# on this machine (public/films/ is ignored by git) and are never published (A8).
set -euo pipefail

root="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$root/apps/site/public/films"
mkdir -p "$out"

# slot | reference folder | start s | length s | crop filter ("" keeps 16:9) | width | sound
slots=(
  "reel|feature-launch/0008-claude-cowork|20|24||1600|yes"
  "launch|launch-film/0007-openai-introducing-gpt5|3|12||1280|no"
  "social|launch-film/0003-claude-duet|4|12|crop=ih*4/5:ih|864|no"
  "feature|feature-launch/0006-elevenlabs-image-video|14|12||960|no"
  "explainer|product-explainer/0001-elevenlabs-agents-architect|36|12||960|no"
  "promo|promo-short/0004-langease-zelios|4|12||960|no"
)

for slot in "${slots[@]}"; do
  IFS="|" read -r name ref start length crop width sound <<<"$slot"
  src="$root/references/$ref/source.mp4"
  if [[ ! -f "$src" ]]; then
    echo "skip $name: $src is not on this machine" >&2
    continue
  fi
  filters="${crop:+$crop,}scale=$width:-2:flags=lanczos,fps=30,format=yuv420p"
  audio=(-an)
  [[ "$sound" == "yes" ]] && audio=(-c:a aac -b:a 128k -ac 2)
  ffmpeg -nostdin -loglevel error -y -ss "$start" -t "$length" -i "$src" \
    -vf "$filters" -c:v libx264 -preset slow -crf 25 -profile:v high \
    "${audio[@]}" -movflags +faststart "$out/$name.mp4"
  ffmpeg -nostdin -loglevel error -y -ss "$start" -i "$src" -frames:v 1 \
    -vf "${crop:+$crop,}scale=$width:-2:flags=lanczos" -q:v 4 "$out/$name.jpg"
  echo "$name: $(du -h "$out/$name.mp4" | cut -f1)"
done
