# Release checklist

Versions are locked workspace-wide (`Cargo.toml` `[workspace.package] version`).
All publishable crates are released with the same number in dependency order.

## Publish order

1. `zberg-macros`
2. `zberg-layout`
3. `zberg-headless`
4. `zberg-style` (needs layout)
5. `zberg-core` (needs macros, layout, headless, style)
6. `zberg-render` (needs core, style)
7. `zberg-shell` (needs core, render, style)
8. `zberg-kit` (needs core; dev-deps render, shell, style)
9. `zberg-cli` (no dependencies)
10. `zberg` (needs core, shell, style, headless, kit)

`zberg-test` is `publish = false`.

## Steps

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p zberg-core --test leak -- --test-threads=1
cargo test -p zberg-cli --test cli -- --include-ignored
bash scripts/publish-dry-run.sh          # before first publish, some crates are registry-blocked
cargo publish -p zberg-macros            # ...in the order above
# after every layer is on crates.io:
STRICT=1 bash scripts/publish-dry-run.sh # must report 0 blocked
```

Smoke test the published artifacts in a clean directory:

```sh
cargo new /tmp/hello-zberg && cd /tmp/hello-zberg
cargo add zberg
# paste the quick-start main.rs, then: cargo check
cargo install zberg-cli --root /tmp/zberg-install
/tmp/zberg-install/bin/zberg new /tmp/zberg-new && (cd /tmp/zberg-new && cargo check)
```

## 0.2.0 — 29 Dec 2026

Published: `zberg-macros`, `zberg-layout`, `zberg-headless`, `zberg-style`,
`zberg-core`, `zberg-render`, `zberg-shell`, `zberg-kit`, `zberg-cli`, `zberg`
(all 0.2.0). Verified with `STRICT=1 bash scripts/publish-dry-run.sh`
(10 verified, 0 blocked), literal `cargo add zberg` + `cargo check`, and
`cargo install zberg-cli` → `zberg new` → `cargo check`.

New crate names introduced in 0.2.0: `zberg-render`, `zberg-shell`, `zberg-cli`.
