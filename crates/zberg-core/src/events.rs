//! Minimal pointer dispatch: hit testing against absolute layout rectangles and
//! bubbling through ancestors. Only click handlers exist; the shell feeds
//! pointer positions into [`dispatch_click`].

use crate::tree::{Element, NodeKind, absolute_rect, children, handler_of, node_kind};

/// Deliver a click at root coordinates. The deepest handler under the point
/// wins; if a node has no handler, the click bubbles to its ancestors.
/// Portal subtrees are checked after the main tree and are not offset by their
/// placeholder position.
pub fn dispatch_click(root: Element, x: f32, y: f32) -> bool {
    let mut portals = Vec::new();
    collect_portals(root, &mut portals);
    for portal in portals {
        for child in children(portal).into_iter().rev() {
            if visit(child, x, y) {
                return true;
            }
        }
    }
    visit(root, x, y)
}

fn visit(element: Element, x: f32, y: f32) -> bool {
    if node_kind(element) == Some(NodeKind::Portal) {
        return false;
    }
    for child in children(element).into_iter().rev() {
        if visit(child, x, y) {
            return true;
        }
    }
    let Some(rect) = absolute_rect(element) else {
        return false;
    };
    let inside = x >= rect.x && y >= rect.y && x < rect.x + rect.width && y < rect.y + rect.height;
    if inside && let Some(handler) = handler_of(element) {
        handler();
        return true;
    }
    false
}

fn collect_portals(element: Element, out: &mut Vec<Element>) {
    if node_kind(element) == Some(NodeKind::Portal) {
        out.push(element);
        return;
    }
    for child in children(element) {
        collect_portals(child, out);
    }
}
