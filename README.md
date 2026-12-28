# Zberg

A native Rust UI toolkit by Atorline. Desktop first, no browser, no webview.

Status: **M6 (~95%)** — pre-beta. Version **0.2.0 is published on crates.io** (29 Dec 2026) for all ten crates. The component kit, facade, and CLI alpha exist and are tested; the production renderer, OS integration, and platform accessibility bridge are M7b work. Not production-ready.

## Crates

| crate | role | state |
|---|---|---|
| `zberg` | facade: re-exports, prelude, `run`, `run_with` | M6, 0.2.0 published |
| `zberg-core` | signals, memos, scopes, retained tree, layout bridge, input, widgets, a11y semantics | M1–M6 |
| `zberg-macros` | `view!` proc macro | M1 subset |
| `zberg-test` | headless harness, counting allocator (`publish = false`) | M1 |
| `zberg-layout` | flex layout over taffy | M2 |
| `zberg-style` | class-to-style engine, light/dark/high-contrast themes | M4 |
| `zberg-headless` | overlay stack, popover placement, menu state | M5 |
| `zberg-kit` | 15 components built on the public core API | M6 |
| `zberg-render` | CPU dev renderer, golden images, pinned Inter metrics | M2/M4/M6 |
| `zberg-shell` | minimal winit + softbuffer window shell | M7a |
| `zberg-cli` | `zberg` binary: `new`, `dev`, `doctor` | M6 alpha |

## Quick start

```rust
use zberg::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let clicks = signal(0);
    zberg::run_with(
        move || {
            column()
                .class("bg-surface p-8 gap-4")
                .child(text(format!("Clicked {} times", clicks.get())))
                .child(
                    Button::new("Click me")
                        .on_click(move || clicks.update(|value| *value += 1))
                        .view(),
                )
                .build()
        },
        zberg::RunOptions::new().title("Hello").size(480, 220),
    )
}
```

From this repository (0.2.0 is not published yet):

```bash
cargo run -p zberg --example hello          # minimal window
cargo run -p zberg-kit --example gallery    # every component, variant, state
cargo run -p zberg-kit --example input      # TextInput + MenuWidget via zberg-shell
```

With the CLI:

```bash
cargo run -p zberg-cli -- new my-app --zberg-path crates/zberg
cd my-app && cargo run
cargo run -p zberg-cli -- doctor
```

## Feature flags (`zberg`)

```toml
[features]
default  = ["desktop", "style", "kit"]
desktop  = ["dep:zberg-shell"]
style    = ["dep:zberg-style"]
headless = ["dep:zberg-headless"]
kit      = ["headless", "style", "dep:zberg-kit"]
```

All six required combinations (default, none, `style`, `headless`, `kit`, all) are checked in CI. The facade only re-exports: `zberg::Signal` is `zberg_core::Signal`.

## Development

```bash
cargo test --workspace
cargo test -p zberg-core --test leak -- --test-threads=1
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
UPDATE_GOLDEN=1 cargo test -p zberg-kit --test golden   # macOS only
UPDATE_SNAPSHOT=1 cargo test -p zberg-kit --test a11y
bash scripts/publish-dry-run.sh
```

CI runs the same on Linux and Windows, plus a feature-matrix job, CLI scaffold E2E, and ordered publish dry-run. macOS golden tests are pinned locally because text rasterization differs across platforms.

## Layout

```
crates/            all workspace members
docs/adr/          architecture decision records
docs/release.md    release order and publish checklist
scripts/           publish dry-run and helpers
plan/              roadmap and milestone plans (project root, outside this repo)
```

The workspace is the single source of truth. Old per-crate repositories are archived; crates.io package names are unaffected.

## License

MIT. See `LICENSE`.
