# ADR-0008 — M7b slice: AccessKit bridge, per-node states, anchored popups

Status: accepted (29 Dec 2026)
Related: D-016, D-017, D-018, D-019

## Context

After 0.2.0 shipped, five gaps remained from the M6 report: no real AccessKit
tree or live-region announcements, no per-node state resolution in the running
window, Select/Combobox had no popup layer (`place_popover` was unused), visual
and `zberg dev` verification had not been exercised, and docs/lint, budget
measurement, and cross-platform golden baselines were missing.

This is a slice of M7b, not the full milestone. M7b still includes clipboard,
IME, file dialogs, drag and drop, menus, multi-window, the GPU backend, damage
tracking, glyph atlas eviction, images, shadows/blur/transforms, fractional
HiDPI, and 24-hour soak.

## Decisions

**D-016 — Real AccessKit tree in core, adapter in shell.**

- `zberg-core` gains an optional `accesskit` feature (dependency
  `accesskit 0.25`). `zberg_core::accesskit::build(root, focused)` returns an
  `AccessKitTree { update, root, a11y, element(), node_id() }`.
- The semantic `a11y_tree` stays dependency-free for snapshots; the AccessKit
  mapping sets roles, labels/values, flags, `Toggled`, `Expanded`, `Invalid`,
  logical-pixel bounds, `Action::Click` on interactive roles, and `Live::Polite`
  / `Live::Assertive` on `Status` / `Alert`.
- `zberg_core::a11y::live_announcements(previous, next)` diffs live regions so
  a persistent banner is not re-announced on every rebuild and inert overlays
  are silent.
- `zberg-shell` owns an `accesskit_winit` 0.34 adapter created before the
  window is shown, feeds it winit events, pushes the per-frame tree update, and
  routes `ActionRequested` (`Click` → `zberg_core::activate`, `Focus` → focus
  path) back into the tree. `ZBERG_A11Y_LOG=1` logs live announcements.
- Remaining: manual screen-reader audits on macOS/Windows/Linux, physical-pixel
  bounds on HiDPI, and incremental updates (every frame currently sends a full
  tree).

**D-017 — Per-node visual states and rebuild-safe interaction paths.**

- `RenderOptions::node_states` adds states to individual elements; global
  `states` remain for scene-wide golden tests. `State::Disabled` is added
  automatically for disabled nodes.
- The shell stores focus, hover, and press as child-index paths from the root
  (`zberg_shell::InteractionState`) and resolves them against the freshly built
  tree every frame, so focus survives per-frame rebuilds.
- Keyboard navigation turns on `FocusVisible`; pointer focus turns it off.
  Hover and press apply to the ancestor chain. Clicking a leaf focuses the
  nearest focusable ancestor.

**D-018 — Anchored popups from `place_popover`.**

- `portal_at(child, x, y)` offsets a portal layer relative to its parent.
  The renderer adds the portal's absolute origin when painting portal content,
  so nested portals line up with `absolute_rect` and hit testing.
- `zberg_core::viewport()` exposes the size passed to the last
  `compute_layout`; `zberg-kit::popup` computes popup size and calls
  `zberg_headless::place_popover` (below, flip above when it overflows, shift
  horizontally). `Select` and `Combobox` cache open/highlight/inset/size in
  signals at open time.
- `Container::focusable(false)` marks composite wrappers as non-tab-stops while
  key events still bubble through them. `focusables()` skips portals in the
  main traversal and visits them once at the end (fixes duplicated portal tab
  stops).
- Remaining: outside-click and Tab-out close, typeahead filtering in Combobox,
  grouped/disabled options.

**D-019 — Budgets measured and enforced by `cargo xtask budget`.**

- `xtask budget` measures structural `size_of` values, the live heap of a
  headless `hello` frame, leak after scope disposal, and steady-state
  allocations per frame, comparing against `budget.toml` (`--write` regenerates
  the baseline; ceilings only ratchet down). Timing is printed for information
  but not enforced because CI jitter exceeds the signal.
- `SignalSlot` moved its subscriber list to a runtime side map so the slot is
  32 bytes (was 64, over the 48-byte Roadmap ceiling).
- The embedded Inter font is subset to Latin + punctuation (876,576 → 114,544
  bytes, per D-003) and release builds set `strip = "symbols"`; the stripped
  `hello` release binary is 3,537,840 bytes, under the 4 MB budget. Goldens are
  byte-identical with the subset font.
- Workspace version is bumped to 0.2.1 for the unreleased changes; 0.2.0 on
  crates.io stays as published.

## Consequences

- Platform assistive technology receives a real AccessKit tree and live-region
  markers; semantic snapshots remain stable.
- Hover, press, focus-visible, and disabled variants work in the running window,
  not only in goldens.
- Select and Combobox have real popups using `place_popover`; `portal_at` is a
  reusable primitive for tooltips, menus, and popovers.
- Budget regressions fail CI; the `alloc_per_frame` baseline is currently 284
  allocations per full rebuild (ratcheted; the steady-state zero target applies
  to the future `anim` scene and remains open).
- Linux and Windows golden baselines are committed under
  `tests/golden/<os>/`; macOS remains the reference path at `tests/golden/`.
