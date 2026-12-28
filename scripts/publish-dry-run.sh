#!/usr/bin/env bash
# Ordered publish dry-run for every publishable crate.
#
# `cargo publish --dry-run` resolves dependencies against crates.io, and a dry
# run never uploads. A crate whose workspace dependencies are at a version that
# is not on crates.io yet therefore cannot pass until those dependencies are
# actually published. This script:
#   - fails on any real packaging error (manifest, build, verify),
#   - reports crates blocked only by unpublished workspace versions,
#   - exits non-zero for blocked crates when STRICT=1 (use during a release
#     after publishing each layer).
set -euo pipefail

CRATES=(
  zberg-macros
  zberg-layout
  zberg-headless
  zberg-style
  zberg-core
  zberg-render
  zberg-kit
  zberg-shell
  zberg-cli
  zberg
)

verified=0
blocked=0
failed=0

for crate in "${CRATES[@]}"; do
  output=$(cargo publish --dry-run -p "$crate" --allow-dirty 2>&1) && status=0 || status=$?
  if [[ $status -eq 0 ]]; then
    echo "ok        $crate"
    verified=$((verified + 1))
  elif grep -q "failed to select a version for the requirement" <<<"$output"; then
    requirement=$(grep -o 'requirement `[^`]*`' <<<"$output" | head -1 || true)
    echo "blocked   $crate ($requirement not on crates.io yet)"
    blocked=$((blocked + 1))
  else
    echo "FAILED    $crate"
    echo "$output" | tail -20
    failed=$((failed + 1))
  fi
done

echo
echo "publish dry-run: $verified verified, $blocked blocked on registry, $failed failed"

if [[ $failed -gt 0 ]]; then
  exit 1
fi
if [[ "${STRICT:-0}" == "1" && $blocked -gt 0 ]]; then
  echo "STRICT=1: blocked crates must be published before their dependents can dry-run" >&2
  exit 1
fi
