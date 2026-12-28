//! Minimal event dispatch: pointer hit testing and keyboard routing.
//!
//! Pointer: deepest handler under the point wins, then bubbles to ancestors.
//! Portals are checked first. Keyboard: the shell tracks a focused element and
//! calls `dispatch_key`, which bubbles until a handler returns `true`.

use crate::a11y::Role;
use crate::tree::{
    Element, NodeKind, absolute_rect, children, handler_of, is_disabled, is_focusable_node,
    is_inert, key_handler_of, node_kind, parent_of_public, role_of,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    Space,
    Escape,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    SelectLeft,
    SelectRight,
    SelectHome,
    SelectEnd,
    Home,
    End,
    Tab,
}

/// Invoke the click handler of a specific element directly (used by the
/// accessibility bridge for `Action::Click`). Disabled and inert elements do
/// nothing and return `false`.
pub fn activate(element: Element) -> bool {
    if is_inert(element) || is_disabled(element) {
        return false;
    }
    if let Some(handler) = handler_of(element) {
        handler();
        true
    } else {
        false
    }
}

pub fn dispatch_click(root: Element, x: f32, y: f32) -> bool {
    let mut portals = Vec::new();
    collect_portals(root, &mut portals);
    for portal in portals {
        for child in children(portal).into_iter().rev() {
            if visit_click(child, x, y) {
                return true;
            }
        }
    }
    visit_click(root, x, y)
}

fn visit_click(element: Element, x: f32, y: f32) -> bool {
    if node_kind(element) == Some(NodeKind::Portal) || is_inert(element) || is_disabled(element) {
        return false;
    }
    for child in children(element).into_iter().rev() {
        if visit_click(child, x, y) {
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

/// Topmost element under the point, portal subtrees first.
pub fn hit_test(root: Element, x: f32, y: f32) -> Option<Element> {
    let mut portals = Vec::new();
    collect_portals(root, &mut portals);
    for portal in portals {
        for child in children(portal).into_iter().rev() {
            if let Some(hit) = hit_visit(child, x, y) {
                return Some(hit);
            }
        }
    }
    hit_visit(root, x, y)
}

fn hit_visit(element: Element, x: f32, y: f32) -> Option<Element> {
    if node_kind(element) == Some(NodeKind::Portal) || is_inert(element) || is_disabled(element) {
        return None;
    }
    for child in children(element).into_iter().rev() {
        if let Some(hit) = hit_visit(child, x, y) {
            return Some(hit);
        }
    }
    let rect = absolute_rect(element)?;
    let inside = x >= rect.x && y >= rect.y && x < rect.x + rect.width && y < rect.y + rect.height;
    inside.then_some(element)
}

/// Nodes with a key handler, in document order (portals included at the end).
pub fn focusables(root: Element) -> Vec<Element> {
    let mut out = Vec::new();
    collect_focusables(root, &mut out, false);
    let mut portals = Vec::new();
    collect_portals(root, &mut portals);
    for portal in portals {
        for child in children(portal) {
            collect_focusables(child, &mut out, false);
        }
    }
    out
}

fn collect_focusables(element: Element, out: &mut Vec<Element>, _in_portal: bool) {
    if node_kind(element) == Some(NodeKind::Portal) || is_inert(element) || is_disabled(element) {
        return;
    }
    let interactive_role = role_of(element).is_some_and(Role::is_interactive);
    if (key_handler_of(element).is_some() || interactive_role) && is_focusable_node(element) {
        out.push(element);
    }
    for child in children(element) {
        collect_focusables(child, out, _in_portal);
    }
}

/// Deliver a key to `target`, bubbling through ancestors until handled.
///
/// Roles with a standard activation key get it for free: Enter and Space on a
/// `Button` invoke its click handler once key handlers decline the event.
pub fn dispatch_key(target: Element, key: Key) -> bool {
    if is_inert(target) || is_disabled(target) {
        return false;
    }
    let mut current = Some(target);
    while let Some(element) = current {
        if let Some(handler) = key_handler_of(element)
            && handler(key)
        {
            return true;
        }
        if matches!(key, Key::Enter | Key::Space)
            && role_of(element) == Some(Role::Button)
            && let Some(click) = handler_of(element)
        {
            click();
            return true;
        }
        current = parent_of_public(element);
    }
    false
}

pub(crate) fn collect_portals(element: Element, out: &mut Vec<Element>) {
    if node_kind(element) == Some(NodeKind::Portal) {
        out.push(element);
        return;
    }
    for child in children(element) {
        collect_portals(child, out);
    }
}
