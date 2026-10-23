#!/usr/bin/env bash
# Runs exactly the checks CI runs (.github/workflows/ci.yml), so a green local run means a green CI run.
# Usage: scripts/check.sh [rust|ts|refs|all]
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
  refs) refs ;;
  # Separate statements, not `rust && ts && refs`: bash ignores `set -e` inside a function
  # that runs as part of an `&&` list, which let a failing check inside `ts` pass silently.
  all)
    rust
    ts
    refs
    ;;
  *)
    echo "usage: $0 [rust|ts|refs|all]" >&2
    exit 2
    ;;
esac
