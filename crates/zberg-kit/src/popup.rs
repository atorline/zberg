//! Anchored popup placement shared by Select and Combobox.
//!
//! Placement uses `zberg_headless::place_popover`: the layer opens below the
//! anchor, flips above when it would overflow the viewport, and shifts
//! horizontally to stay inside it. The computed coordinates are stored as an
//! inset relative to the trigger origin, which is where the portal layer is
//! anchored in the tree.

use zberg_core::{Element, absolute_rect, viewport};
use zberg_headless::{Align, Placement, Rect, Side, place_popover};

pub(crate) const POPUP_ROW_HEIGHT: f32 = 32.0;
pub(crate) const POPUP_GAP: f32 = 4.0;
pub(crate) const POPUP_PADDING: f32 = 4.0;

/// Estimated size of a popup with `rows` options. Layout uses the same
/// constants so the painted list matches the placement box.
pub(crate) fn popup_size(trigger: Element, rows: usize, min_width: f32) -> (f32, f32) {
    let anchor_width = absolute_rect(trigger)
        .map(|rect| rect.width)
        .unwrap_or(min_width);
    let width = anchor_width.max(min_width);
    let count = rows.max(1) as f32;
    let height = count * POPUP_ROW_HEIGHT + (count - 1.0) * POPUP_GAP + POPUP_PADDING * 2.0 + 2.0; // border
    (width, height)
}

/// Place a popup of `size` relative to `trigger` inside the last laid-out
/// viewport. Returns the inset relative to the trigger origin (top-left).
pub(crate) fn popup_inset(trigger: Element, size: (f32, f32)) -> (f32, f32) {
    let Some(rect) = absolute_rect(trigger) else {
        return (0.0, POPUP_ROW_HEIGHT + 4.0);
    };
    let view = viewport();
    // Headless callers may not have laid out a full window; expand the
    // viewport so placement is computed against the anchor instead of (0, 0).
    let vw = if view.width > 0.0 {
        view.width
    } else {
        rect.x + rect.width + size.0 + 32.0
    };
    let vh = if view.height > 0.0 {
        view.height
    } else {
        rect.y + rect.height + size.1 + 32.0
    };
    let anchor = Rect::new(rect.x, rect.y, rect.width, rect.height);
    let placed = place_popover(
        anchor,
        size,
        (vw, vh),
        Placement::new(Side::Bottom, Align::Start),
    );
    (placed.x - rect.x, placed.y - rect.y)
}
