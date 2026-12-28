# ADR-0006 — Accessibility semantics live in core; accesskit bridge in M7b

Status: accepted (29 Dec 2026)
Related: D-010

## Context

M6 requires every kit component to expose a snapshot-able accessibility tree, a role, a name, and state (checked, disabled, busy, selected, expanded, required, invalid). `accesskit` is the planned platform bridge (M7b), but pulling accesskit into `zberg-core` now would couple the headless core to a platform adapter before the node model is stable. The kit also must not reach into private tree storage to attach semantics.

The kit needs two different "off" states:

- **inert**: removed from pointer hits, focus, keyboard routing, and the accessibility tree (e.g. a modal backdrop).
- **disabled**: still visible and still present in the accessibility tree with `disabled`, but not clickable, focusable, or keyboard-active.

## Decision

- `zberg-core` owns the semantic vocabulary: `a11y::Role` (modelled after accesskit's role names), `A11yAttrs`, `A11yNode`, and `a11y_tree(root)`.
- Builders on `Container` attach semantics through the public API: `role`, `aria_label`, `aria_value`, `aria_disabled`, `aria_busy`, `aria_selected`, `aria_checked`, `aria_expanded`, `aria_modal`, `aria_required`, `aria_invalid`.
- `Container::inert(true)` removes a subtree from hits/focus/keys/a11y. `Container::disabled(true)` blocks hits/focus/keys and marks the subtree disabled in the a11y tree.
- Interactive roles (`Role::is_interactive`) are focusable even without a key handler, so a button only needs a click handler. `dispatch_key` synthesises Enter/Space activation for `Role::Button` when key handlers decline the key.
- `a11y_tree` produces a deterministic text format used as snapshot tests (`crates/zberg-kit/tests/a11y.snap`).
- The accesskit mapping, live-region announcements, and platform AT integration are M7b work. No `accesskit` dependency is added in M6.

## Consequences

- Kit components and third-party widgets use the same public API to describe semantics.
- Snapshot tests are fast, dependency-free, and run on every platform.
- The gate item "snapshot pohon accesskit" is satisfied at the semantic-tree level, not yet at the accesskit node level. This is recorded as an M6 gap carried into M7b.
- Per-node state resolution (true `hover`, `active`, `focus-visible` for the focused node) also belongs to the renderer/M7b. M6 golden tests supply `RenderOptions::states` explicitly and kit components dim disabled controls with a base class so disabled is visible today.
