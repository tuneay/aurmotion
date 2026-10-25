#!/bin/zsh
# render.sh <name> <script.ts>: one golden example through the engine, as the report measured it.
#   accept (packages/sdk/scripts/golden.ts) → final video with its nine gates → telemetry and the
#   L1 rules → the document linter (the brain's WebAssembly core).
# Out: target/tmp/golden/<name>/{batch,document,render-document}.json, film.mp4 (+ .gates.json,
# .render.json), telemetry.json, telemetry.txt, lint.txt.
# Needs: `cargo build --release --locked -p atelier-engine --bin atelier-doc-apply`,
# `-p atelier-render-worker`, `-p atelier-perception --features eval --bin atelier-telemetry` and
# `pnpm --filter @atelier/api-brain build:engine` (the core); fonts under $ATELIER_FONTS
# (default: the repository's fonts/, `python3 -I fonts/_tools/fetch.py hanken-grotesk`).
set -e
TOOLS=${0:A:h}
REPO=${TOOLS:h:h:h}
cd $REPO
export PATH="$(brew --prefix rustup)/bin:$PATH"
O=target/tmp/golden/$1
FONT="${ATELIER_FONTS:-$REPO/fonts}/hanken-grotesk/HankenGrotesk[wght].ttf"
FONT_HASH=cd9f2c1750ab4ce6ec421198723606eab73756a193766bffd7dfd9fb5b5faad8
MARK_HASH=b87178c5ac1fef413e8e24be4a44dfe151589129de75c2252676db390e3ebeb7
# The engine cannot draw the official mark: docs/marka/simge.svg cuts its sparkle with an SVG mask
# (`UnsupportedVector: group has a mask`). The render reads this derivative instead: the sparkle
# as a reversed subpath under the nonzero rule, without the mask's 0.8-unit rounding. Not a
# brand asset; it lives only under target/.
DERIVED=$REPO/target/tmp/golden/simge-nomask.svg
DERIVED_HASH=c3f83d2da7c9a02494f85619d2336e09551cdee5232806e0b19639381c915cf2
mkdir -p $O
cat > $DERIVED <<'EOF'
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-2 -1 106 98" width="106" height="98">
<!-- Render-only derivative of docs/marka/simge.svg without its mask: the sparkle is a reversed subpath under the nonzero rule; its 0.8-unit rounding is not reproduced. Not a brand asset. -->
<path fill="#0a0a0a" fill-rule="nonzero" d="M-1.2 48A48.6 48.6 0 1 1 96 48A48.6 48.6 0 1 1 -1.2 48ZM72 0H102V96H72ZM69.11 4.52A2 2 0 0 0 72 2.73L72 6.49ZM69.11 91.48A2 2 0 0 1 72 93.27L72 89.51ZM43 26.5C43 38.33 33.33 48 21.5 48C33.33 48 43 57.67 43 69.5C43 57.67 52.67 48 64.5 48C52.67 48 43 38.33 43 26.5Z"/>
</svg>
EOF
node packages/sdk/scripts/golden.ts $2 $O
sed "s/$MARK_HASH/$DERIVED_HASH/" $O/document.json > $O/render-document.json
target/release/atelier-render-worker $O/render-document.json film $O/film.mp4 "$FONT" $DERIVED
print "failed gates: $(jq -c '[.lines[] | select(.passed | not) | .gate]' $O/film.mp4.gates.json)"
# The telemetry checks every file's BLAKE3 against the hash it is given: a stale hash fails here.
jq -n --slurpfile d $O/render-document.json --arg f "$FONT" --arg fh $FONT_HASH \
  --arg m $DERIVED --arg mh $DERIVED_HASH \
  '{document: $d[0], assets: {($fh): $f, ($mh): $m},
    shots: [$d[0].nodes | to_entries[] | select(.value.kind == "scene") | .key]}' \
  > $O/telemetry-request.json
target/release/atelier-telemetry < $O/telemetry-request.json > $O/telemetry.json
jq -r '.measured[].text' $O/telemetry.json > $O/telemetry.txt
node $TOOLS/lint.ts $O/document.json > $O/lint.txt
grep -E "⚠|✖" $O/telemetry.txt || true
cat $O/lint.txt
