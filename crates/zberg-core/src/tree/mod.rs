//! Retained node tree. Nodes are created once; nothing here knows about layout,
//! painting, or events.

pub(crate) mod node;

pub use node::NODE_RECORD_SIZE;
pub(crate) use node::{NodeRecord, TextRef, append_child, create_node, detach_locked};

use crate::a11y::{A11yAttrs, Role};
use crate::arena::Handle;
use crate::reactive::runtime::{memo_read, with_rt};
use crate::text::TextStyle;
use zberg_layout::{LayoutRect, LayoutStyle};
use zberg_style::Style;

pub(crate) type NodeId = Handle;

/// Opaque, `Copy` handle to a fragment root in the tree.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Element(pub(crate) NodeId);

impl Element {
    pub(crate) fn from_id(id: NodeId) -> Self {
        Self(id)
    }
}

/// What a node draws. Layout and styling arrive in later milestones.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeKind {
    Row,
    Column,
    Stack,
    Text,
    Spacer,
    Portal,
}

/// Children in document order.
pub fn children(element: Element) -> Vec<Element> {
    with_rt(|rt| {
        let nodes = rt.nodes.borrow();
        let mut out = Vec::new();
        let mut cursor = match nodes.get(element.0) {
            Ok(node) => node.first_child,
            Err(_) => return out,
        };
        while let Some(id) = cursor {
            out.push(Element::from_id(id));
            cursor = nodes.get(id).ok().and_then(|node| node.next);
        }
        out
    })
}

pub fn node_kind(element: Element) -> Option<NodeKind> {
    with_rt(|rt| rt.nodes.borrow().get(element.0).ok().map(|node| node.kind))
}

/// Resolve the text of a text node, including a bound signal or memo.
pub fn node_text(element: Element) -> Option<String> {
    let text_ref = with_rt(|rt| {
        rt.nodes
            .borrow()
            .get(element.0)
            .ok()
            .and_then(|node| match &node.text {
                Some(TextRef::Static(id)) => Some(TextRef::Static(*id)),
                Some(TextRef::Memo(id)) => Some(TextRef::Memo(*id)),
                None => None,
            })
    })?;

    match text_ref {
        TextRef::Static(id) => with_rt(|rt| rt.texts.borrow().get(id).ok().cloned()),
        TextRef::Memo(id) => Some(memo_read::<String>(id)),
    }
}

pub fn node_count() -> usize {
    with_rt(|rt| rt.nodes.borrow().len())
}

pub(crate) fn set_layout_style(element: Element, style: LayoutStyle) {
    with_rt(|rt| {
        rt.styles.borrow_mut().insert(element.0, style);
    });
}

#[cfg(feature = "text")]
pub(crate) fn layout_style(element: Element) -> LayoutStyle {
    with_rt(|rt| {
        if let Some(style) = rt.styles.borrow().get(&element.0) {
            return *style;
        }
        fallback_style(node_kind(element))
    })
}

#[cfg(feature = "text")]
fn fallback_style(kind: Option<NodeKind>) -> LayoutStyle {
    match kind {
        Some(NodeKind::Column | NodeKind::Portal) => {
            LayoutStyle::new().direction(zberg_layout::FlexDirection::Column)
        }
        _ => LayoutStyle::new(),
    }
}

pub(crate) fn set_text_style(element: Element, style: TextStyle) {
    with_rt(|rt| {
        rt.text_styles.borrow_mut().insert(element.0, style);
    });
}

#[cfg(feature = "text")]
pub(crate) fn text_style(element: Element) -> TextStyle {
    with_rt(|rt| {
        rt.text_styles
            .borrow()
            .get(&element.0)
            .copied()
            .unwrap_or_default()
    })
}

#[cfg(feature = "text")]
pub(crate) fn set_layout(element: Element, rect: LayoutRect) {
    with_rt(|rt| {
        rt.layouts.borrow_mut().insert(element.0, rect);
    });
}

#[cfg(feature = "text")]
pub(crate) fn clear_layouts() {
    with_rt(|rt| rt.layouts.borrow_mut().clear());
}

/// Computed rectangle relative to the parent. Available after `compute_layout`.
pub fn node_layout(element: Element) -> Option<LayoutRect> {
    with_rt(|rt| rt.layouts.borrow().get(&element.0).copied())
}

pub(crate) fn set_visual_style(element: Element, style: Style) {
    with_rt(|rt| {
        rt.visual_styles.borrow_mut().insert(element.0, style);
    });
}

/// Parsed class style attached to a node, if any.
pub fn node_style(element: Element) -> Option<Style> {
    with_rt(|rt| rt.visual_styles.borrow().get(&element.0).cloned())
}

/// Typography stored on a text node.
#[cfg(feature = "text")]
pub fn node_text_style(element: Element) -> crate::text::TextStyle {
    text_style(element)
}

pub(crate) fn parent_of(element: Element) -> Option<Element> {
    with_rt(|rt| {
        rt.nodes
            .borrow()
            .get(element.0)
            .ok()
            .and_then(|node| node.parent)
            .map(Element::from_id)
    })
}

/// Absolute rectangle in root coordinates. `node_layout` is parent-relative.
pub fn absolute_rect(element: Element) -> Option<LayoutRect> {
    let own = node_layout(element)?;
    let mut x = own.x;
    let mut y = own.y;
    let mut parent = parent_of(element);
    while let Some(current) = parent {
        let rect = node_layout(current)?;
        x += rect.x;
        y += rect.y;
        parent = parent_of(current);
    }
    Some(LayoutRect {
        x,
        y,
        width: own.width,
        height: own.height,
    })
}

pub(crate) fn set_handler(element: Element, handler: std::rc::Rc<dyn Fn()>) {
    with_rt(|rt| {
        rt.handlers.borrow_mut().insert(element.0, handler);
    });
}

pub(crate) fn handler_of(element: Element) -> Option<std::rc::Rc<dyn Fn()>> {
    with_rt(|rt| rt.handlers.borrow().get(&element.0).cloned())
}

/// Parent of a node, if it is attached.
pub fn parent_of_public(element: Element) -> Option<Element> {
    parent_of(element)
}

pub(crate) fn set_key_handler(
    element: Element,
    handler: std::rc::Rc<dyn Fn(crate::events::Key) -> bool>,
) {
    with_rt(|rt| {
        rt.key_handlers.borrow_mut().insert(element.0, handler);
    });
}

pub(crate) fn key_handler_of(
    element: Element,
) -> Option<std::rc::Rc<dyn Fn(crate::events::Key) -> bool>> {
    with_rt(|rt| rt.key_handlers.borrow().get(&element.0).cloned())
}

pub(crate) fn set_inert(element: Element, value: bool) {
    with_rt(|rt| {
        if value {
            rt.inert.borrow_mut().insert(element.0);
        } else {
            rt.inert.borrow_mut().remove(&element.0);
        }
    });
}

/// True when this node or any ancestor is inert.
pub fn is_inert(element: Element) -> bool {
    let mut current = Some(element);
    while let Some(node) = current {
        if with_rt(|rt| rt.inert.borrow().contains(&node.0)) {
            return true;
        }
        current = parent_of(node);
    }
    false
}

pub(crate) fn set_disabled(element: Element, value: bool) {
    with_rt(|rt| {
        if value {
            rt.disabled.borrow_mut().insert(element.0);
        } else {
            rt.disabled.borrow_mut().remove(&element.0);
        }
    });
}

/// True when this node or any ancestor is disabled.
pub fn is_disabled(element: Element) -> bool {
    let mut current = Some(element);
    while let Some(node) = current {
        if with_rt(|rt| rt.disabled.borrow().contains(&node.0)) {
            return true;
        }
        current = parent_of(node);
    }
    false
}

pub(crate) fn set_a11y(element: Element, attrs: A11yAttrs) {
    with_rt(|rt| {
        rt.a11y.borrow_mut().insert(element.0, attrs);
    });
}

/// Accessibility metadata attached to a node, if any.
pub fn a11y_attrs(element: Element) -> Option<A11yAttrs> {
    with_rt(|rt| rt.a11y.borrow().get(&element.0).cloned())
}

/// Semantic role attached to a node, if any.
pub fn role_of(element: Element) -> Option<Role> {
    with_rt(|rt| {
        rt.a11y
            .borrow()
            .get(&element.0)
            .and_then(|attrs| attrs.role)
    })
}

pub(crate) fn set_not_focusable(element: Element, value: bool) {
    with_rt(|rt| {
        if value {
            rt.not_focusable.borrow_mut().insert(element.0);
        } else {
            rt.not_focusable.borrow_mut().remove(&element.0);
        }
    });
}

/// False when the element is an explicit non-tab-stop (composite wrappers).
pub fn is_focusable_node(element: Element) -> bool {
    with_rt(|rt| !rt.not_focusable.borrow().contains(&element.0))
}
