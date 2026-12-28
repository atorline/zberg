//! Real AccessKit tree mapping for the semantic tree in [`crate::a11y`].
//!
//! Feature-gated behind `accesskit`. The semantic `a11y_tree` remains the
//! dependency-free snapshot format; this module maps the same annotations to
//! `accesskit::Node`s for the platform bridge in `zberg-shell`.
//!
//! Live regions: `Status` nodes get `Live::Polite`, `Alert` nodes get
//! `Live::Assertive`, so assistive technology announces new or changed toast
//! and banner content when the tree update arrives.

use std::collections::HashMap;

use crate::a11y::{A11yAttrs, A11yNode, Role, a11y_tree, subtree_text};
use crate::tree::{Element, a11y_attrs, absolute_rect, children, is_disabled, is_inert};
use accesskit::{
    Action, Invalid, Live, Node, NodeId, Role as AkRole, Toggled, TreeId, TreeInfo, TreeUpdate,
};

/// An AccessKit tree update plus the lookup tables the shell needs to route
/// action requests back into the Zberg tree.
pub struct AccessKitTree {
    pub update: TreeUpdate,
    pub root: NodeId,
    /// The semantic tree this update was built from, used for live-region diffs.
    pub a11y: A11yNode,
    elements: HashMap<NodeId, Element>,
    nodes: HashMap<Element, NodeId>,
}

impl AccessKitTree {
    /// Zberg element that produced an AccessKit node, if any.
    pub fn element(&self, id: NodeId) -> Option<Element> {
        self.elements.get(&id).copied()
    }

    /// AccessKit node for a Zberg element, if the element is exposed.
    pub fn node_id(&self, element: Element) -> Option<NodeId> {
        self.nodes.get(&element).copied()
    }
}

fn map_role(role: Role) -> AkRole {
    match role {
        Role::Group => AkRole::Group,
        Role::Window => AkRole::Window,
        Role::Button => AkRole::Button,
        Role::Image => AkRole::Image,
        Role::Label => AkRole::Label,
        Role::TextInput => AkRole::TextInput,
        Role::MultilineTextInput => AkRole::MultilineTextInput,
        Role::CheckBox => AkRole::CheckBox,
        Role::RadioGroup => AkRole::RadioGroup,
        Role::RadioButton => AkRole::RadioButton,
        Role::Switch => AkRole::Switch,
        Role::ComboBox => AkRole::ComboBox,
        Role::ListBox => AkRole::ListBox,
        Role::ListBoxOption => AkRole::ListBoxOption,
        Role::Alert => AkRole::Alert,
        Role::Status => AkRole::Status,
        Role::TabList => AkRole::TabList,
        Role::Tab => AkRole::Tab,
        Role::TabPanel => AkRole::TabPanel,
        Role::Heading => AkRole::Heading,
    }
}

fn has_click_action(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::CheckBox
            | Role::RadioButton
            | Role::Switch
            | Role::ComboBox
            | Role::Tab
            | Role::ListBoxOption
    )
}

struct Builder {
    next: u64,
    nodes: Vec<Option<Node>>,
    elements: HashMap<NodeId, Element>,
    node_ids: HashMap<Element, NodeId>,
}

impl Builder {
    fn new() -> Self {
        Self {
            next: 0,
            nodes: Vec::new(),
            elements: HashMap::new(),
            node_ids: HashMap::new(),
        }
    }

    fn alloc(&mut self) -> NodeId {
        let id = NodeId(self.next);
        self.next += 1;
        self.nodes.push(None);
        id
    }

    fn set(&mut self, id: NodeId, node: Node) {
        self.nodes[id.0 as usize] = Some(node);
    }

    #[allow(clippy::too_many_arguments)]
    fn make_node(
        &mut self,
        element: Option<Element>,
        role: Role,
        name: String,
        attrs: &A11yAttrs,
        disabled: bool,
        child_ids: &[NodeId],
    ) -> NodeId {
        let id = self.alloc();
        let mut node = Node::new(map_role(role));
        if role == Role::Label {
            if !name.is_empty() {
                node.set_value(name);
            }
        } else if !name.is_empty() {
            node.set_label(name);
        }
        if let Some(value) = &attrs.value {
            node.set_value(value.clone());
        }
        if disabled || attrs.disabled {
            node.set_disabled();
        }
        if attrs.busy {
            node.set_busy();
        }
        if attrs.selected {
            node.set_selected(true);
        }
        if attrs.required {
            node.set_required();
        }
        if attrs.modal {
            node.set_modal();
        }
        if attrs.invalid {
            node.set_invalid(Invalid::True);
        }
        if let Some(checked) = attrs.checked {
            node.set_toggled(Toggled::from(checked));
        }
        if let Some(expanded) = attrs.expanded {
            node.set_expanded(expanded);
        }
        match role {
            Role::Status => node.set_live(Live::Polite),
            Role::Alert => node.set_live(Live::Assertive),
            _ => {}
        }
        if has_click_action(role) {
            node.add_action(Action::Click);
        }
        if let Some(element) = element
            && let Some(rect) = bounds_of(element)
        {
            node.set_bounds(rect);
        }
        if !child_ids.is_empty() {
            node.set_children(child_ids.to_vec());
        }
        self.set(id, node);
        if let Some(element) = element {
            self.elements.insert(id, element);
            self.node_ids.insert(element, id);
        }
        id
    }
}

/// Bounds in logical pixels; the shell adapter scales if needed (AccessKit
/// expects physical pixels and the shell's window scale is applied by the
/// platform adapter from the window; logical coordinates are used here until
/// per-monitor scaling lands in M7b HiDPI work).
fn bounds_of(element: Element) -> Option<accesskit::Rect> {
    let rect = absolute_rect(element)?;
    Some(accesskit::Rect {
        x0: rect.x as f64,
        y0: rect.y as f64,
        x1: (rect.x + rect.width) as f64,
        y1: (rect.y + rect.height) as f64,
    })
}

/// Build the AccessKit tree update for `root`. `focused` is the Zberg element
/// that currently has keyboard focus; the update's focus falls back to the
/// root node when it is absent or not exposed.
pub fn build(root: Element, focused: Option<Element>) -> AccessKitTree {
    let mut builder = Builder::new();

    let root_attrs = a11y_attrs(root).unwrap_or_default();
    let root_id = if root_attrs.role.is_some() {
        visit(root, root_attrs, &mut builder)
    } else {
        let child_ids = collect_children(root, &mut builder);
        let name = root_attrs.label.clone().unwrap_or_default();
        builder.make_node(None, Role::Group, name, &root_attrs, false, &child_ids)
    };

    let focus = focused
        .and_then(|element| builder.node_ids.get(&element).copied())
        .unwrap_or(root_id);

    let nodes: Vec<(NodeId, Node)> = builder
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(index, node)| node.clone().map(|node| (NodeId(index as u64), node)))
        .collect();
    let update = TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(root_id)),
        tree_id: TreeId::ROOT,
        focus,
    };
    AccessKitTree {
        update,
        root: root_id,
        a11y: a11y_tree(root),
        elements: builder.elements,
        nodes: builder.node_ids,
    }
}

fn collect_children(element: Element, builder: &mut Builder) -> Vec<NodeId> {
    let mut out = Vec::new();
    for child in children(element) {
        collect_node(child, &mut out, builder);
    }
    out
}

fn collect_node(element: Element, out: &mut Vec<NodeId>, builder: &mut Builder) {
    if is_inert(element) {
        return;
    }
    let attrs = a11y_attrs(element).unwrap_or_default();
    if attrs.role.is_some() {
        out.push(visit(element, attrs, builder));
    } else if let Some(label) = attrs.label.clone() {
        let child_ids = collect_children(element, builder);
        let mut group = attrs;
        group.label = Some(label.clone());
        let id = builder.make_node(
            Some(element),
            Role::Group,
            label,
            &group,
            is_disabled(element),
            &child_ids,
        );
        out.push(id);
    } else {
        for child in children(element) {
            collect_node(child, out, builder);
        }
    }
}

fn visit(element: Element, attrs: A11yAttrs, builder: &mut Builder) -> NodeId {
    let role = attrs.role.unwrap_or(Role::Group);
    let name = attrs.label.clone().unwrap_or_else(|| subtree_text(element));
    let child_ids = collect_children(element, builder);
    builder.make_node(
        Some(element),
        role,
        name,
        &attrs,
        is_disabled(element),
        &child_ids,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::Key;
    use crate::view::{column, row, text};
    use crate::widgets::TextInput;
    use crate::{Role, Signal, signal};

    fn node(tree: &AccessKitTree, id: NodeId) -> &Node {
        tree.update
            .nodes
            .iter()
            .find(|(node_id, _)| *node_id == id)
            .map(|(_, node)| node)
            .expect("node")
    }

    #[test]
    fn maps_roles_names_states_and_actions() {
        let checked: Signal<bool> = signal(true);
        let view = column()
            .role(Role::Group)
            .aria_label("Form")
            .child(
                row()
                    .role(Role::Button)
                    .aria_label("Save")
                    .child(text("Save"))
                    .build(),
            )
            .child(
                row()
                    .role(Role::CheckBox)
                    .aria_label("Accept")
                    .aria_checked(checked.get())
                    .child(text("Accept"))
                    .build(),
            )
            .child(TextInput::new("hello").view())
            .build();
        let tree = build(view, None);
        assert_eq!(tree.update.nodes.len(), 4);
        assert_eq!(tree.update.focus, tree.root);
        let root = node(&tree, tree.root);
        assert_eq!(root.role(), AkRole::Group);
        assert_eq!(root.label(), Some("Form"));
        let children = root.children();
        assert_eq!(children.len(), 3);

        let save = node(&tree, children[0]);
        assert_eq!(save.role(), AkRole::Button);
        assert_eq!(save.label(), Some("Save"));
        assert!(save.supports_action(Action::Click));

        let accept = node(&tree, children[1]);
        assert_eq!(accept.role(), AkRole::CheckBox);
        assert_eq!(accept.toggled(), Some(Toggled::True));
        assert!(accept.supports_action(Action::Click));

        let input = node(&tree, children[2]);
        assert_eq!(input.role(), AkRole::TextInput);
        assert_eq!(input.value(), Some("hello"));
    }

    #[test]
    fn focus_maps_to_the_focused_element() {
        let save = row()
            .role(Role::Button)
            .aria_label("Save")
            .on_key(|key| key == Key::Enter)
            .build();
        let cancel = row().role(Role::Button).aria_label("Cancel").build();
        let view = column().child(save).child(cancel).build();
        let tree = build(view, Some(cancel));
        assert_eq!(
            tree.update.focus,
            tree.node_id(cancel).expect("cancel node")
        );
        assert_eq!(tree.element(tree.update.focus), Some(cancel));
    }

    #[test]
    fn live_regions_are_marked_polite_and_assertive() {
        let view = column()
            .child(row().role(Role::Status).aria_label("Saved").build())
            .child(
                row()
                    .role(Role::Alert)
                    .aria_label("Failed")
                    .child(text("Failed"))
                    .build(),
            )
            .build();
        let tree = build(view, None);
        let root = node(&tree, tree.root);
        let children = root.children();
        assert_eq!(node(&tree, children[0]).live(), Some(Live::Polite));
        assert_eq!(node(&tree, children[1]).live(), Some(Live::Assertive));
    }

    #[test]
    fn inert_subtrees_are_absent_and_bounds_are_set_after_layout() {
        let hidden = row().role(Role::Button).aria_label("Hidden").build();
        let shown = row()
            .style(crate::LayoutStyle::new().size(80.0, 20.0))
            .role(Role::Button)
            .aria_label("Shown")
            .build();
        let view = column()
            .style(crate::LayoutStyle::new().size(100.0, 100.0))
            .child(column().inert(true).child(hidden).build())
            .child(shown)
            .build();
        let mut engine = crate::TextEngine::new();
        crate::compute_layout(view, crate::Size::new(100.0, 100.0), &mut engine).expect("layout");
        let tree = build(view, None);
        let root = node(&tree, tree.root);
        assert_eq!(root.children().len(), 1);
        let bounds = node(&tree, root.children()[0]).bounds().expect("bounds");
        assert_eq!((bounds.x0, bounds.x1), (0.0, 80.0));
    }
}
