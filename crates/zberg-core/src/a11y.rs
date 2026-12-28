//! Accessibility semantics stored beside the node tree.
//!
//! Components describe what a node *is* (role, name, value, state) with the
//! `aria_*` builders on [`Container`](crate::Container). This module turns
//! those annotations into a small, deterministic tree that tests can snapshot.
//! The platform bridge (accesskit) maps [`Role`] and [`A11yNode`] in M7b.

use crate::NodeKind;
use crate::tree::{Element, children, is_inert, node_kind, node_text};

/// Semantic role of a node, modelled after accesskit's role set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Group,
    Window,
    Button,
    Image,
    Label,
    TextInput,
    MultilineTextInput,
    CheckBox,
    RadioGroup,
    RadioButton,
    Switch,
    ComboBox,
    ListBox,
    ListBoxOption,
    Alert,
    Status,
    TabList,
    Tab,
    TabPanel,
    Heading,
}

impl Role {
    /// True for roles that participate in keyboard focus by default.
    pub fn is_interactive(self) -> bool {
        matches!(
            self,
            Role::Button
                | Role::TextInput
                | Role::MultilineTextInput
                | Role::CheckBox
                | Role::RadioButton
                | Role::Switch
                | Role::ComboBox
                | Role::ListBoxOption
                | Role::Tab
        )
    }

    pub fn name(self) -> &'static str {
        match self {
            Role::Group => "Group",
            Role::Window => "Window",
            Role::Button => "Button",
            Role::Image => "Image",
            Role::Label => "Label",
            Role::TextInput => "TextInput",
            Role::MultilineTextInput => "MultilineTextInput",
            Role::CheckBox => "CheckBox",
            Role::RadioGroup => "RadioGroup",
            Role::RadioButton => "RadioButton",
            Role::Switch => "Switch",
            Role::ComboBox => "ComboBox",
            Role::ListBox => "ListBox",
            Role::ListBoxOption => "ListBoxOption",
            Role::Alert => "Alert",
            Role::Status => "Status",
            Role::TabList => "TabList",
            Role::Tab => "Tab",
            Role::TabPanel => "TabPanel",
            Role::Heading => "Heading",
        }
    }
}

/// Accessibility metadata attached to a single node.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct A11yAttrs {
    pub role: Option<Role>,
    pub label: Option<String>,
    pub value: Option<String>,
    pub disabled: bool,
    pub busy: bool,
    pub selected: bool,
    pub checked: Option<bool>,
    pub expanded: Option<bool>,
    pub modal: bool,
    pub required: bool,
    pub invalid: bool,
}

/// A resolved accessibility node. Text descendants become the computed name
/// when no explicit label was attached.
#[derive(Clone, Debug, PartialEq)]
pub struct A11yNode {
    pub role: Role,
    pub name: String,
    pub value: Option<String>,
    pub disabled: bool,
    pub busy: bool,
    pub selected: bool,
    pub checked: Option<bool>,
    pub expanded: Option<bool>,
    pub modal: bool,
    pub required: bool,
    pub invalid: bool,
    pub children: Vec<A11yNode>,
}

impl A11yNode {
    /// Find the first descendant with the given role and name.
    pub fn find(&self, role: Role, name: &str) -> Option<&A11yNode> {
        if self.role == role && self.name == name {
            return Some(self);
        }
        self.children
            .iter()
            .find_map(|child| child.find(role, name))
    }

    /// Collect every descendant with the given role in document order.
    pub fn find_all(&self, role: Role) -> Vec<&A11yNode> {
        let mut out = Vec::new();
        self.collect(role, &mut out);
        out
    }

    fn collect<'a>(&'a self, role: Role, out: &mut Vec<&'a A11yNode>) {
        if self.role == role {
            out.push(self);
        }
        for child in &self.children {
            child.collect(role, out);
        }
    }
}

impl std::fmt::Display for A11yNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.fmt_indented(f, 0)
    }
}

impl A11yNode {
    fn fmt_indented(&self, f: &mut std::fmt::Formatter<'_>, depth: usize) -> std::fmt::Result {
        for _ in 0..depth {
            write!(f, "  ")?;
        }
        write!(f, "{}", self.role.name())?;
        if !self.name.is_empty() {
            write!(f, " \"{}\"", self.name)?;
        }
        if let Some(value) = &self.value {
            write!(f, " value=\"{}\"", value.replace('\n', "\\n"))?;
        }
        if self.disabled {
            write!(f, " disabled")?;
        }
        if self.busy {
            write!(f, " busy")?;
        }
        if self.selected {
            write!(f, " selected")?;
        }
        if let Some(checked) = self.checked {
            write!(f, " checked={checked}")?;
        }
        if let Some(expanded) = self.expanded {
            write!(f, " expanded={expanded}")?;
        }
        if self.modal {
            write!(f, " modal")?;
        }
        if self.required {
            write!(f, " required")?;
        }
        if self.invalid {
            write!(f, " invalid")?;
        }
        for child in &self.children {
            writeln!(f)?;
            child.fmt_indented(f, depth + 1)?;
        }
        Ok(())
    }
}

/// Build the accessibility tree rooted at `root`. Inert subtrees are skipped.
/// Nodes without a role are transparent: their children are hoisted, but an
/// explicit label still creates a `Group`.
pub fn a11y_tree(root: Element) -> A11yNode {
    let mut children = Vec::new();
    collect_children(root, &mut children);
    let attrs = crate::tree::a11y_attrs(root).unwrap_or_default();
    if attrs.role.is_some() {
        return make_node(root, attrs, children);
    }
    A11yNode {
        role: Role::Group,
        name: attrs.label.unwrap_or_default(),
        value: None,
        disabled: false,
        busy: false,
        selected: false,
        checked: None,
        expanded: None,
        modal: false,
        required: false,
        invalid: false,
        children,
    }
}

fn collect_children(element: Element, out: &mut Vec<A11yNode>) {
    for child in children(element) {
        collect_node(child, out);
    }
}

fn collect_node(element: Element, out: &mut Vec<A11yNode>) {
    if is_inert(element) {
        return;
    }
    let attrs = crate::tree::a11y_attrs(element).unwrap_or_default();
    let role = attrs
        .role
        .or_else(|| attrs.label.as_ref().map(|_| Role::Group));
    if let Some(role) = role {
        let mut nested = Vec::new();
        collect_children(element, &mut nested);
        let mut attrs = attrs;
        attrs.role = Some(role);
        out.push(make_node_with(element, attrs, nested));
    } else {
        collect_children(element, out);
    }
}

fn make_node(element: Element, attrs: A11yAttrs, children: Vec<A11yNode>) -> A11yNode {
    make_node_with(element, attrs, children)
}

fn make_node_with(element: Element, mut attrs: A11yAttrs, children: Vec<A11yNode>) -> A11yNode {
    let role = attrs.role.unwrap_or(Role::Group);
    let name = attrs.label.take().unwrap_or_else(|| {
        let mut text = String::new();
        collect_text(element, &mut text);
        text.trim().to_string()
    });
    let disabled = attrs.disabled || crate::tree::is_disabled(element);
    A11yNode {
        role,
        name,
        value: attrs.value,
        disabled,
        busy: attrs.busy,
        selected: attrs.selected,
        checked: attrs.checked,
        expanded: attrs.expanded,
        modal: attrs.modal,
        required: attrs.required,
        invalid: attrs.invalid,
        children,
    }
}

/// Concatenate the text of a subtree, skipping inert branches.
pub fn subtree_text(element: Element) -> String {
    let mut text = String::new();
    collect_text(element, &mut text);
    text.trim().to_string()
}

fn collect_text(element: Element, out: &mut String) {
    if is_inert(element) {
        return;
    }
    if node_kind(element) == Some(NodeKind::Text) {
        if let Some(text) = node_text(element) {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(&text);
        }
        return;
    }
    for child in children(element) {
        collect_text(child, out);
    }
}

/// How urgently a live-region change should be announced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Politeness {
    /// `Status` regions (info, success).
    Polite,
    /// `Alert` regions (warning, danger).
    Assertive,
}

/// A new or changed live-region message between two frames.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveAnnouncement {
    pub politeness: Politeness,
    pub message: String,
}

fn collect_live(node: &A11yNode, out: &mut Vec<LiveAnnouncement>) {
    let politeness = match node.role {
        Role::Status => Some(Politeness::Polite),
        Role::Alert => Some(Politeness::Assertive),
        _ => None,
    };
    if let Some(politeness) = politeness {
        let message = if !node.name.is_empty() {
            node.name.clone()
        } else {
            node.value.clone().unwrap_or_default()
        };
        if !message.is_empty() {
            out.push(LiveAnnouncement {
                politeness,
                message,
            });
        }
    }
    for child in &node.children {
        collect_live(child, out);
    }
}

/// Compare the live regions (`Status` and `Alert` nodes) of two frames and
/// return messages that are new or changed in `next`. Unchanged live regions
/// are not announced again on every rebuild.
pub fn live_announcements(previous: Option<&A11yNode>, next: &A11yNode) -> Vec<LiveAnnouncement> {
    let mut before = Vec::new();
    if let Some(previous) = previous {
        collect_live(previous, &mut before);
    }
    let mut now = Vec::new();
    collect_live(next, &mut now);
    now.into_iter()
        .filter(|announcement| !before.contains(announcement))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{column, row, text};
    use crate::widgets::Overlay;

    fn toast(message: &str) -> crate::Element {
        row()
            .role(Role::Status)
            .aria_label(message)
            .child(text(message))
            .build()
    }

    fn alert(message: &str) -> crate::Element {
        row()
            .role(Role::Alert)
            .aria_label(message)
            .child(text(message))
            .build()
    }

    #[test]
    fn live_announcements_fire_only_for_new_or_changed_regions() {
        let frame1 = a11y_tree(column().child(toast("Saved")).build());
        let none = live_announcements(None, &frame1);
        assert_eq!(
            none,
            vec![LiveAnnouncement {
                politeness: Politeness::Polite,
                message: "Saved".into()
            }]
        );
        // Rebuilding the same view does not announce again.
        let frame2 = a11y_tree(column().child(toast("Saved")).build());
        assert!(live_announcements(Some(&frame1), &frame2).is_empty());
        // A new alert is assertive; the unchanged toast is not repeated.
        let frame3 = a11y_tree(
            column()
                .child(toast("Saved"))
                .child(alert("Failed"))
                .build(),
        );
        assert_eq!(
            live_announcements(Some(&frame2), &frame3),
            vec![LiveAnnouncement {
                politeness: Politeness::Assertive,
                message: "Failed".into()
            }]
        );
        // Changing the message announces the new text.
        let frame4 = a11y_tree(column().child(toast("Saved again")).build());
        assert_eq!(
            live_announcements(Some(&frame3), &frame4),
            vec![LiveAnnouncement {
                politeness: Politeness::Polite,
                message: "Saved again".into()
            }]
        );
    }

    #[test]
    fn live_regions_inside_inert_overlays_are_silent() {
        let dialog = Overlay::new(1);
        dialog.open();
        let root = dialog.view(
            || column().child(toast("Background saved")).build(),
            |_| column().child(alert("Dialog error")).build(),
        );
        let tree = a11y_tree(root);
        let messages: Vec<String> = live_announcements(None, &tree)
            .into_iter()
            .map(|announcement| announcement.message)
            .collect();
        assert_eq!(messages, vec!["Dialog error".to_string()]);
    }
}
