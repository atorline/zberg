//! Public element construction API. This is the path used by `view!`.

mod container;
mod text;

use crate::tree::set_layout_style;
pub use container::{Container, column, row, stack};
pub use text::{TextSource, text, text_with_style};
use zberg_layout::LayoutStyle;

use crate::tree::{Element, NodeKind, append_child, create_node};

/// An empty leaf. Spacing lives in the layout style, not in the node.
pub fn spacer() -> Element {
    let element = create_node(NodeKind::Spacer, None);
    set_layout_style(element, LayoutStyle::new());
    element
}

/// Overlay root: the subtree is laid out and painted after the main tree, at
/// the viewport origin. Not yet clipped or focus-trapped.
pub fn portal(child: Element) -> Element {
    let element = create_node(NodeKind::Portal, None);
    set_layout_style(
        element,
        LayoutStyle::new()
            .direction(zberg_layout::FlexDirection::Column)
            .position(zberg_layout::Position::Absolute),
    );
    append_child(element, child);
    element
}

/// Portal whose content is offset by `(x, y)` relative to the portal's parent.
/// The renderer paints portal content above the main tree, so this is how
/// anchored popups place their layer without being clipped or overpainted.
pub fn portal_at(child: Element, x: f32, y: f32) -> Element {
    let element = create_node(NodeKind::Portal, None);
    set_layout_style(
        element,
        LayoutStyle::new()
            .direction(zberg_layout::FlexDirection::Column)
            .position(zberg_layout::Position::Absolute)
            .padding(zberg_layout::EdgeInsets {
                top: y,
                right: 0.0,
                bottom: 0.0,
                left: x,
            }),
    );
    append_child(element, child);
    element
}
