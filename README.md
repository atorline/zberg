# Zberg

A native Rust UI toolkit by Atorline. Desktop first, no browser, no webview.

Status: **M1**. The reactive core and retained tree work; layout, rendering, input, and widgets are in progress. Nothing here is production-ready.

## Crates

| crate | role | state |
|---|---|---|
| `zberg` | facade: re-exports, prelude, `run()` | placeholder (M6) |
| `zberg-core` | signals, memos, scopes, retained tree | M1 |
| `zberg-macros` | `view!` proc macro | M1 subset |
| `zberg-test` | headless harness, counting allocator | M1 |
| `zberg-layout` | flex layout over taffy | M2 |
| `zberg-style` | class-to-style engine | M4 |
| `zberg-headless` | focus, dialog, overlay primitives | M5 |
| `zberg-kit` | component kit | M6 |
| `zberg-render` | CPU dev renderer, golden images | M2/M4 |
| `zberg-shell` | minimal winit + softbuffer window shell | M7a |

## Quick start

```rust
use zberg_core::{column, signal, view};

let name = signal("Zberg".to_string());
let read = name.read_only();

let root = view! {
    <column>
        <text>{"hello"}</text>
        <text>{read}</text>
    </column>
};
```

## Development

```bash
cargo test --workspace
cargo test -p zberg-core --test leak -- --test-threads=1
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

CI runs the same on Linux and Windows. macOS is verified locally.

## Layout

```
crates/            all workspace members
docs/adr/          architecture decision records (repo root of the project)
plan/              roadmap and milestone plans (project root, outside this repo)
```

The workspace is the single source of truth. Old per-crate repositories are archived; crates.io package names are unaffected.

## License

MIT. See `LICENSE`.
