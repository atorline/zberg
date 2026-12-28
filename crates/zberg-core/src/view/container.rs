//! Layout containers. Layout itself arrives in M2.

use crate::a11y::{A11yAttrs, Role};
use crate::tree::{
    Element, NodeKind, append_child, create_node, set_a11y, set_disabled, set_handler, set_inert,
    set_key_handler, set_layout_style, set_not_focusable, set_visual_style,
};
use std::rc::Rc;
use zberg_layout::{FlexDirection, LayoutStyle};
use zberg_style::{LayoutDelta, Style};

/// A container under construction. Call [`Container::build`] to attach it to the tree.
pub struct Container {
    kind: NodeKind,
    children: Vec<Element>,
    style: Option<LayoutStyle>,
    visual: Option<Style>,
    click: Option<Rc<dyn Fn()>>,
    key: Option<Rc<dyn Fn(crate::events::Key) -> bool>>,
    inert: bool,
    disabled: bool,
    focusable: bool,
    a11y: A11yAttrs,
}

impl Container {
    fn new(kind: NodeKind) -> Self {
        Self {
            kind,
            children: Vec::new(),
            style: None,
            visual: None,
            click: None,
            key: None,
            inert: false,
            disabled: false,
            focusable: true,
            a11y: A11yAttrs::default(),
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

    /// Apply utility classes. Parse errors panic until the `class!` macro can
    /// reject them at compile time.
    pub fn class(mut self, classes: &str) -> Self {
        let parsed = Style::parse(classes).unwrap_or_else(|error| panic!("{error}"));
        let delta = parsed.layout(&[]);
        let mut style = self.style.take().unwrap_or_else(|| self.default_style());
        apply_layout_delta(&mut style, &delta);
        self.style = Some(style);
        self.visual = Some(parsed);
        self
    }

    /// Attach a click handler. Events arrive through `dispatch_click`.
    pub fn on_click(mut self, handler: impl Fn() + 'static) -> Self {
        self.click = Some(Rc::new(handler));
        self
    }

    /// Mark the node and its subtree inert: no pointer hits, no focus, no keys.
    pub fn inert(mut self, value: bool) -> Self {
        self.inert = value;
        self
    }

    /// Disable the node and its subtree: still visible and present in the
    /// accessibility tree, but not clickable, focusable, or keyboard-active.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Whether this node itself is a Tab stop when it has a key handler or an
    /// interactive role. Composite wrappers set `false` so only their inner
    /// controls receive focus, while key events still bubble through the wrapper.
    pub fn focusable(mut self, value: bool) -> Self {
        self.focusable = value;
        self
    }

    /// Semantic role for the accessibility tree.
    pub fn role(mut self, role: Role) -> Self {
        self.a11y.role = Some(role);
        self
    }

    /// Accessible name. Overrides the computed name from descendant text.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.a11y.label = Some(label.into());
        self
    }

    /// Accessible value, e.g. the current text of an input.
    pub fn aria_value(mut self, value: impl Into<String>) -> Self {
        self.a11y.value = Some(value.into());
        self
    }

    pub fn aria_disabled(mut self, value: bool) -> Self {
        self.a11y.disabled = value;
        self
    }

    pub fn aria_busy(mut self, value: bool) -> Self {
        self.a11y.busy = value;
        self
    }

    pub fn aria_selected(mut self, value: bool) -> Self {
        self.a11y.selected = value;
        self
    }

    pub fn aria_checked(mut self, value: bool) -> Self {
        self.a11y.checked = Some(value);
        self
    }

    pub fn aria_expanded(mut self, value: bool) -> Self {
        self.a11y.expanded = Some(value);
        self
    }

    pub fn aria_modal(mut self, value: bool) -> Self {
        self.a11y.modal = value;
        self
    }

    pub fn aria_required(mut self, value: bool) -> Self {
        self.a11y.required = value;
        self
    }

    pub fn aria_invalid(mut self, value: bool) -> Self {
        self.a11y.invalid = value;
        self
    }

    /// Attach a key handler. Returning `true` marks the key handled.
    pub fn on_key(mut self, handler: impl Fn(crate::events::Key) -> bool + 'static) -> Self {
        self.key = Some(Rc::new(handler));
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
        if let Some(visual) = self.visual {
            set_visual_style(element, visual);
        }
        if let Some(click) = self.click {
            set_handler(element, click);
        }
        if let Some(key) = self.key {
            set_key_handler(element, key);
        }
        if self.inert {
            set_inert(element, true);
        }
        if self.disabled {
            set_disabled(element, true);
        }
        if !self.focusable {
            set_not_focusable(element, true);
        }
        if self.a11y != A11yAttrs::default() {
            set_a11y(element, self.a11y);
        }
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

fn apply_layout_delta(style: &mut LayoutStyle, delta: &LayoutDelta) {
    if let Some(value) = delta.padding {
        style.padding = value;
    }
    if let Some(value) = delta.gap {
        style.gap = value;
    }
    if let Some(value) = delta.width {
        style.width = value;
    }
    if let Some(value) = delta.height {
        style.height = value;
    }
    if let Some(value) = delta.max_width {
        style.max_width = value;
    }
    if let Some(value) = delta.flex_grow {
        style.flex_grow = value;
    }
    if let Some(value) = delta.direction {
        style.direction = value;
    }
}
