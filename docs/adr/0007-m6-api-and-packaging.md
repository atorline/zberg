# ADR-0007 — M6 API shape, facade, and CLI packaging

Status: accepted (29 Dec 2026)
Related: D-011, D-012, D-013, D-014

## Context

M6 asks four open questions: how many core components (12 or 15), whether `Select` and `Combobox` merge, whether the entry point is one function or two, and whether the CLI lives in the workspace. It also needs a component convention that works with Zberg's rebuild-per-dirty-frame model rather than a fine-grained binding model.

## Decisions

**D-011 — Component convention.** Every kit component is a builder struct (`Button::new("Save").variant(...).size(...).on_click(...).view()`).

- Two-way state (checked, selected, on) is a `Signal<T>` owned by the application. One-way props (labels, options, disabled, loading, invalid, required) are plain values read when the view is rebuilt.
- The kit size enum is `ControlSize` (`Sm`, `Md`, `Lg`), not `Size`, because `zberg_core::Size` is a layout dimension pair and would collide in glob preludes.
- Shared vocabulary: `Variant` (Primary, Secondary, Ghost, Danger), `ControlSize`, `Tone` (Info, Success, Warning, Danger).
- Styling uses only parsed utility classes. Disabled dimming is a base `opacity-50` class until per-node state resolution exists; focus-visible uses the `focus-visible:border-focus-ring` variant.

**D-012 — 15 components, Select and Combobox stay separate.**

- Core twelve: Button, IconButton, TextInput, TextArea, Checkbox, Radio, Switch, Select, Combobox, Field, Banner, Tabs.
- Support three: Badge, Avatar, Toast.
- `Select` is a closed cycling control (no text entry); `Combobox` is an editable input with a toggle button and Up/Down option stepping. They share styling but not behavior. A popup layer for both is M7b.
- Toast carries `Status`/`Alert` roles (live-region semantics) but does not announce through the platform yet; the live region bridge is M7b.

**D-013 — Two entry functions, re-export-only facade.**

- `zberg::run(root)` uses defaults; `zberg::run_with(root, RunOptions::new().title(..).size(..).theme(..))` takes explicit options. `RunOptions` is the only facade-owned type; it converts into `zberg_shell::ShellOptions`.
- Everything else in `zberg` is `pub use`: `zberg::Signal` is `zberg_core::Signal`, `zberg::kit` is `zberg_kit`, `zberg::style` is `zberg_style`, `zberg::shell` is `zberg_shell`.
- Features: `default = ["desktop", "style", "kit"]`; `desktop = ["dep:zberg-shell"]`; `style = ["dep:zberg-style"]`; `headless = ["dep:zberg-headless"]`; `kit = ["headless", "style", "dep:zberg-kit"]`.
- No `gpu` feature is declared while no GPU backend exists; declaring a no-op feature would lie.

**D-014 — CLI stays in the monorepo, as a dependency-free binary.**

- `crates/zberg-cli` produces the `zberg` binary and is not linked to the UI crates (`[dependencies]` is empty).
- `new` generates a project; `dev` polls source mtimes and restarts `cargo run` (not hot reload); `doctor` prints platform, backend, font directories, and current limits truthfully.
- `zberg new` writes `zberg = "0.2"` by default; `--zberg-path` points at a local facade for developing Zberg itself (used by the scaffold E2E test).

## Consequences

- Kit code depends only on `zberg-core`'s public API; the dependency tree of `zberg-kit` has a single Zberg edge.
- Feature matrix builds are checked in CI across the six required combinations.
- Publish dry-run is ordered but cannot fully pass until 0.2.0 workspace crates exist on crates.io; the script separates packaging failures from registry-blocked crates (see `scripts/publish-dry-run.sh`).
