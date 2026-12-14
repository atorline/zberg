//! Layout containers. Layout itself arrives in M2.

use crate::tree::{Element, NodeKind, append_child, create_node, set_layout_style};
use zberg_layout::{FlexDirection, LayoutStyle};

/// A container under construction. Call [`Container::build`] to attach it to the tree.
pub struct Container {
    kind: NodeKind,
    children: Vec<Element>,
    style: Option<LayoutStyle>,
}

impl Container {
    fn new(kind: NodeKind) -> Self {
        Self {
            kind,
            children: Vec::new(),
            style: None,
        }
    }

    pub fn child(mut self, child: Element) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = Element>) -> Self {
        self.children.extend(children);
        self
    }

    /// Replace the layout style. Direction always follows the container kind
    /// (`column()` stays a column); use [`Container::direction`] to override.
    pub fn style(mut self, mut style: LayoutStyle) -> Self {
        style.direction = self.default_direction();
        self.style = Some(style);
        self
    }

    /// Override the main axis direction set by the container kind.
    pub fn direction(mut self, direction: FlexDirection) -> Self {
        let mut style = self.style.take().unwrap_or_else(|| self.default_style());
        style.direction = direction;
        self.style = Some(style);
        self
    }

    fn default_direction(&self) -> FlexDirection {
        match self.kind {
            NodeKind::Column => FlexDirection::Column,
            _ => FlexDirection::Row,
        }
    }

    fn default_style(&self) -> LayoutStyle {
        LayoutStyle::new().direction(self.default_direction())
    }

    pub fn build(self) -> Element {
        let element = create_node(self.kind, None);
        let style = self.style.unwrap_or_else(|| self.default_style());
        set_layout_style(element, style);
        for child in self.children {
            append_child(element, child);
        }
        element
    }
}

pub fn row() -> Container {
    Container::new(NodeKind::Row)
}

pub fn column() -> Container {
    Container::new(NodeKind::Column)
}

pub fn stack() -> Container {
    Container::new(NodeKind::Stack)
}
