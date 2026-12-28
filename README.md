# Zberg

A native Rust UI toolkit by Atorline. Desktop first, no browser, no webview.

Status: **M6 done · M7b slice on main** — pre-beta. Version **0.2.0 is published on crates.io** (29 Dec 2026) for all ten crates; `main` carries unreleased changes under **0.2.1** (AccessKit bridge, per-node states, Select/Combobox popups, budget xtask, cross-platform goldens). The full M7b scope (clipboard, IME, dialogs, multi-window, GPU, damage tracking, HiDPI, soak) is still ahead. Not production-ready.

## Crates

| crate | role | state |
|---|---|---|
| `zberg` | facade: re-exports, prelude, `run`, `run_with` | M6, 0.2.0 published |
| `zberg-core` | signals, memos, scopes, retained tree, layout bridge, input, widgets, a11y + AccessKit mapping (feature `accesskit`), popup primitives | M1–M7b slice |
| `zberg-macros` | `view!` proc macro | M1 subset |
| `zberg-test` | headless harness, counting allocator (`publish = false`) | M1 |
| `zberg-layout` | flex layout over taffy | M2 |
| `zberg-style` | class-to-style engine, light/dark/high-contrast themes | M4 |
| `zberg-headless` | overlay stack, popover placement, menu state | M5 |
| `zberg-kit` | 15 components built on the public core API | M6 |
| `zberg-render` | CPU dev renderer, golden images, pinned Inter metrics | M2/M4/M6 |
| `zberg-shell` | winit + softbuffer shell, AccessKit adapter, per-node states | M7a + M7b slice |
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

All six required combinations (default, none, `style`, `headless`, `kit`, all) are checked in CI. The facade only re-exports: `zberg::Signal` is `zberg_core::Signal`. `desktop` also enables `zberg-core/accesskit` through the shell.

## Accessibility, states, and popups

- `zberg_core::a11y_tree` is the dependency-free semantic tree used in snapshots; `zberg_core::accesskit::build` maps the same annotations to a real `accesskit::TreeUpdate` (roles, names, values, flags, bounds, `Click` actions, `Live::Polite`/`Assertive` on `Status`/`Alert`). The shell owns the `accesskit_winit` adapter and routes accessibility clicks/focus back into the tree. `ZBERG_A11Y_LOG=1` prints live-region announcements.
- Hover, press, focus-visible, and disabled variants resolve per node in the running window (`RenderOptions::node_states` + `zberg_shell::InteractionState`, which keeps focus/hover/press as tree paths so they survive per-frame rebuilds).
- `Select` and `Combobox` open an anchored popup placed with `zberg_headless::place_popover` via `portal_at`; the popup flips above the trigger when it would overflow the viewport.

## Development

```bash
cargo test --workspace
cargo test -p zberg-core --test leak -- --test-threads=1
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
UPDATE_GOLDEN=1 cargo test -p zberg-kit --test golden   # macOS only
UPDATE_SNAPSHOT=1 cargo test -p zberg-kit --test a11y
bash scripts/publish-dry-run.sh
cargo xtask budget          # structural, heap, allocation ceilings from budget.toml
```

CI runs the same on Linux and Windows, plus feature-matrix, CLI scaffold E2E, ordered publish dry-run, and budget jobs. Golden baselines live in `tests/golden/` on macOS and `tests/golden/linux` / `tests/golden/windows` elsewhere; the `goldens` workflow_dispatch job (input `update_goldens`) regenerates the non-macOS baselines as artifacts.

## Layout

```
crates/            all workspace members
docs/adr/          architecture decision records
docs/release.md    release order and checklist
docs/release.md    release order and publish checklist
scripts/           publish dry-run and helpers
plan/              roadmap and milestone plans (project root, outside this repo)
```

The workspace is the single source of truth. Old per-crate repositories are archived; crates.io package names are unaffected.

## License

MIT. See `LICENSE`.
