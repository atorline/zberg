//! Minimal pointer dispatch: hit testing against absolute layout rectangles and
//! bubbling through ancestors. Only click handlers exist; the shell feeds
//! pointer positions into [`dispatch_click`].

use crate::tree::{Element, absolute_rect, children, handler_of};

/// Deliver a click at root coordinates. The deepest handler under the point
/// wins; if a node has no handler, the click bubbles to its ancestors.
/// Returns `true` if a handler ran.
pub fn dispatch_click(root: Element, x: f32, y: f32) -> bool {
    // Children are checked in reverse paint order, so the topmost sibling wins.
    for child in children(root).into_iter().rev() {
        if dispatch_click(child, x, y) {
            return true;
        }
    }
    let Some(rect) = absolute_rect(root) else {
        return false;
    };
    let inside = x >= rect.x && y >= rect.y && x < rect.x + rect.width && y < rect.y + rect.height;
    if inside && let Some(handler) = handler_of(root) {
        handler();
        return true;
    }
    false
}
