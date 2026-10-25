#!/usr/bin/env bash
# Runs exactly the checks CI runs (.github/workflows/ci.yml), so a green local run means a green CI run.
# Usage: scripts/check.sh [rust|media|ts|types|tokens|refs|brain|api|evals|all]
set -euo pipefail
cd "$(dirname "$0")/.."

# The font families the Rust tests set text in. Font files stay outside git (ADR 0020); fetch.py
# downloads the missing ones from their pinned commits and checks each SHA-256, and leaves files
# already present alone. A test without its font fails; it never skips (ADR 0036).
TEST_FONTS=(fraunces bodoni-moda newsreader jetbrains-mono)

rust() {
  python3 -I fonts/_tools/fetch.py "${TEST_FONTS[@]}" >/dev/null
  # The desktop shell embeds the panel (apps/desktop/dist) at compile time and is built on macOS
  # only (ADR 0067); there the panel comes first. Linux builds the crate's pure parts.
  if [[ "$(uname)" == Darwin ]]; then
    pnpm install --frozen-lockfile --reporter=silent
    pnpm --filter @atelier/desktop --silent build >/dev/null
  fi
  cargo fmt --all --check
  cargo clippy --workspace --all-targets --locked --quiet -- -D warnings
  cargo test --workspace --locked --quiet
}

# The media tests alone: atelier-media encodes synthetic frames (no GPU) and has them decoded by
# FFmpeg and, on macOS, by AVFoundation (ADR 0040). CI's macOS job runs this; `rust` covers it
# everywhere else.
media() {
  cargo test -p atelier-media --locked --quiet
}

ts() {
  pnpm install --frozen-lockfile --reporter=silent
  pnpm exec biome ci .
  pnpm -r typecheck
  pnpm -r --if-present test
  # The marketing site must prerender to static HTML (ADR 0038).
  pnpm --filter @atelier/site --silent build >/dev/null
}

# packages/types is generated from atelier-doc, atelier-code, atelier-perception and atelier-desktop
# (ADR 0016, 0065, 0067): Rust writes the JSON Schema, json-schema-to-typescript writes the
# TypeScript, Biome formats both. If regenerating changes them, the committed files were stale.
types() {
  local generated=(
    packages/types/schema/atelier.schema.json packages/types/src/index.ts
    packages/types/schema/code.schema.json packages/types/src/code.ts
    packages/types/schema/agent.schema.json packages/types/src/agent.ts
    packages/types/schema/desktop.schema.json packages/types/src/desktop.ts
  )
  local before after
  before=$(git hash-object "${generated[@]}")
  pnpm install --frozen-lockfile --reporter=silent
  cargo run --locked --quiet -p atelier-doc --bin atelier-doc-schema -- "${generated[0]}"
  cargo run --locked --quiet -p atelier-code --bin atelier-code-schema -- "${generated[2]}"
  cargo run --locked --quiet -p atelier-perception --bin atelier-perception-schema -- "${generated[4]}"
  cargo run --locked --quiet -p atelier-desktop --bin atelier-desktop-schema -- "${generated[6]}"
  pnpm --filter @atelier/types --silent run generate
  pnpm exec biome format --write "${generated[@]}" >/dev/null
  after=$(git hash-object "${generated[@]}")
  if [[ "$before" != "$after" ]]; then
    echo "error: packages/types was stale; commit the regenerated files" >&2
    return 1
  fi
}

# A code-backed primitive's TypeScript is checked against the generated logic API and compiled to
# the JavaScript the engine runs (ADR 0046); the contract pins both by hash. If compiling changes
# the committed JavaScript, it was stale.
primitives() {
  local dir=crates/atelier-motion/primitives
  local tsc=packages/types/node_modules/.bin/tsc
  local before after
  pnpm install --frozen-lockfile --reporter=silent
  before=$(git hash-object "$dir"/*/*.js)
  "$tsc" -p "$dir/tsconfig.json"
  "$tsc" -p "$dir/tsconfig.emit.json"
  after=$(git hash-object "$dir"/*/*.js)
  if [[ "$before" != "$after" ]]; then
    echo "error: compiled primitive logic was stale; commit the JavaScript and its new hash" >&2
    return 1
  fi
}

# packages/tokens/tokens.json is the single source of the UI design tokens (ADR 0026). The generator
# writes the TypeScript, the CSS and the atelier-tokens Rust module; Biome and rustfmt format them.
# If regenerating changes them, the committed files were stale.
tokens() {
  local generated=(packages/tokens/src/index.ts packages/tokens/tokens.css crates/atelier-tokens/src/lib.rs)
  local before after
  before=$(git hash-object "${generated[@]}")
  pnpm install --frozen-lockfile --reporter=silent
  pnpm --filter @atelier/tokens --silent run generate
  pnpm exec biome format --write "${generated[0]}" "${generated[1]}" >/dev/null
  rustfmt --edition 2024 "${generated[2]}"
  after=$(git hash-object "${generated[@]}")
  if [[ "$before" != "$after" ]]; then
    echo "error: design tokens were stale; commit the regenerated files" >&2
    return 1
  fi
}

# The brain's engine (ADR 0074): atelier-core as WebAssembly (its exports linted on wasm32 too) and
# the script sandbox's process, then the brain's tests that run on them: the core gives the golden
# documents, the sandbox gives the Node host's batches and source maps, a film session's four returns.
brain() {
  pnpm install --frozen-lockfile --reporter=silent
  cargo clippy -p atelier-core --target wasm32-unknown-unknown --locked --quiet -- -D warnings
  pnpm --filter @atelier/api-brain --silent build:engine
  pnpm --filter @atelier/api-brain --silent test:engine
}

# The API (ADR 0079, 0080): identity against a real Postgres, the migrations, row-level security,
# the mirror, the routes and the end-to-end sign in on a fake WorkOS. CI gives a service container
# (ATELIER_TEST_DATABASE_URL); elsewhere the tests start a cluster of their own with initdb in a
# temporary folder and remove it after, so an installed Postgres 17 is enough.
api() {
  pnpm install --frozen-lockfile --reporter=silent
  pnpm --filter @atelier/api-brain --silent test:api
}

# The golden set and the evals' derived files (ADR 0103): no GPU, no cargo, no model. Each rendered
# document's state hash, frame-hash range, canonical telemetry and asset BLAKE3s are checked
# against its pair; every derived file is built twice, the builds must be byte-identical and equal
# to the committed one. The bit-for-bit render reproduction is local (evals/scripts/reproduce.ts).
evals() {
  pnpm install --frozen-lockfile --reporter=silent
  pnpm --filter @atelier/evals --silent run verify
}

# The catalog builder validates every meta.json and rewrites the generated files.
# If rewriting changes them, the committed catalog was stale.
refs() {
  local generated=(references/catalog.json references/INDEX.md references/techniques.md)
  local before after
  before=$(git hash-object "${generated[@]}")
  python3 references/_tools/build_catalog.py
  after=$(git hash-object "${generated[@]}")
  if [[ "$before" != "$after" ]]; then
    echo "error: reference catalog was stale; commit the regenerated files" >&2
    return 1
  fi
}

case "${1:-all}" in
  rust) rust ;;
  media) media ;;
  ts) ts ;;
  types)
    types
    primitives
    ;;
  tokens) tokens ;;
  refs) refs ;;
  brain) brain ;;
  api) api ;;
  evals) evals ;;
  # Separate statements, not `rust && ts && refs`: bash ignores `set -e` inside a function
  # that runs as part of an `&&` list, which let a failing check inside `ts` pass silently.
  all)
    rust
    ts
    types
    primitives
    tokens
    refs
    brain
    api
    evals
    ;;
  *)
    echo "usage: $0 [rust|media|ts|types|tokens|refs|brain|api|evals|all]" >&2
    exit 2
    ;;
esac
