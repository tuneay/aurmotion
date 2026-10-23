#!/usr/bin/env bash
# Runs exactly the checks CI runs (.github/workflows/ci.yml), so a green local run means a green CI run.
# Usage: scripts/check.sh [rust|ts|types|refs|all]
set -euo pipefail
cd "$(dirname "$0")/.."

rust() {
  cargo fmt --all --check
  cargo clippy --workspace --all-targets --locked --quiet -- -D warnings
  cargo test --workspace --locked --quiet
}

ts() {
  pnpm install --frozen-lockfile --reporter=silent
  pnpm exec biome ci .
  pnpm -r typecheck
  pnpm -r --if-present test
}

# packages/types is generated from atelier-doc (ADR 0016): Rust writes the JSON Schema,
# json-schema-to-typescript writes the TypeScript, Biome formats both. If regenerating changes
# them, the committed files were stale.
types() {
  local generated=(packages/types/schema/atelier.schema.json packages/types/src/index.ts)
  local before after
  before=$(git hash-object "${generated[@]}")
  pnpm install --frozen-lockfile --reporter=silent
  cargo run --locked --quiet -p atelier-doc --bin atelier-doc-schema -- "${generated[0]}"
  pnpm --filter @atelier/types --silent run generate
  pnpm exec biome format --write "${generated[@]}" >/dev/null
  after=$(git hash-object "${generated[@]}")
  if [[ "$before" != "$after" ]]; then
    echo "error: packages/types was stale; commit the regenerated files" >&2
    return 1
  fi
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
  ts) ts ;;
  types) types ;;
  refs) refs ;;
  # Separate statements, not `rust && ts && refs`: bash ignores `set -e` inside a function
  # that runs as part of an `&&` list, which let a failing check inside `ts` pass silently.
  all)
    rust
    ts
    types
    refs
    ;;
  *)
    echo "usage: $0 [rust|ts|types|refs|all]" >&2
    exit 2
    ;;
esac
