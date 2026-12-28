//! Interaction state that survives per-frame rebuilds.
//!
//! Zberg rebuilds the retained tree in a fresh scope every dirty frame, so
//! `Element` handles from the previous frame are gone. Focus, hover, and press
//! are therefore stored as child-index paths from the root and resolved against
//! the new tree after layout. The resolved elements feed both key dispatch and
//! per-node visual states for the renderer.

use zberg_core::{Element, children, focusables, parent};
use zberg_style::State;

/// Path of child indices from `root` to `target`, or `None` when `target` is
/// not attached under `root`.
pub fn path_of(root: Element, target: Element) -> Option<Vec<usize>> {
    if root == target {
        return Some(Vec::new());
    }
    for (index, child) in children(root).into_iter().enumerate() {
        if let Some(mut tail) = path_of(child, target) {
            let mut path = Vec::with_capacity(tail.len() + 1);
            path.push(index);
            path.append(&mut tail);
            return Some(path);
        }
    }
    None
}

/// Resolve a child-index path in `root`.
pub fn element_at(root: Element, path: &[usize]) -> Option<Element> {
    let mut current = root;
    for &index in path {
        current = *children(current).get(index)?;
    }
    Some(current)
}

/// Ancestor chain from `target` up to and including `root`.
pub fn ancestor_chain(root: Element, target: Element) -> Vec<Element> {
    let mut chain = Vec::new();
    let mut current = Some(target);
    while let Some(element) = current {
        chain.push(element);
        if element == root {
            break;
        }
        current = parent(element);
    }
    chain
}

/// Nearest focusable ancestor of `hit` (including `hit` itself).
pub fn nearest_focusable(focusable: &[Element], hit: Element) -> Option<Element> {
    let mut current = Some(hit);
    while let Some(element) = current {
        if focusable.contains(&element) {
            return Some(element);
        }
        current = parent(element);
    }
    None
}

/// Focus, hover, and press state stored as paths so it survives rebuilds.
#[derive(Clone, Debug, Default)]
pub struct InteractionState {
    /// Path of the focused element from the root.
    pub focused_path: Option<Vec<usize>>,
    /// True after keyboard navigation; false after pointer focus. Controls the
    /// `FocusVisible` state (focus ring).
    pub focus_visible: bool,
    /// Path of the element under the pointer.
    pub hovered_path: Option<Vec<usize>>,
    /// Path of the element held down by the pointer.
    pub pressed_path: Option<Vec<usize>>,
}

/// Result of resolving [`InteractionState`] against the current tree.
#[derive(Clone, Debug, Default)]
pub struct ResolvedState {
    /// Tab stops in document order for the current tree.
    pub focusables: Vec<Element>,
    /// Currently focused element in the current tree.
    pub focused: Option<Element>,
    /// Per-node states for `RenderOptions::node_states`.
    pub states: Vec<(Element, State)>,
}

impl InteractionState {
    /// Resolve against the freshly built and laid out tree. Falls back to the
    /// first focusable when the stored target disappeared or became unfocusable
    /// (for example when an overlay makes the main content inert).
    pub fn resolve(&mut self, root: Element) -> ResolvedState {
        let list = focusables(root);
        let mut focused = self
            .focused_path
            .as_ref()
            .and_then(|path| element_at(root, path))
            .filter(|element| list.contains(element));
        if focused.is_none() {
            focused = list.first().copied();
        }
        self.focused_path = focused.and_then(|element| path_of(root, element));

        let mut states = Vec::new();
        if let Some(path) = &self.hovered_path
            && let Some(element) = element_at(root, path)
        {
            for node in ancestor_chain(root, element) {
                states.push((node, State::Hover));
            }
        }
        if let Some(path) = &self.pressed_path
            && let Some(element) = element_at(root, path)
        {
            for node in ancestor_chain(root, element) {
                states.push((node, State::Active));
            }
        }
        if self.focus_visible
            && let Some(element) = focused
        {
            states.push((element, State::FocusVisible));
        }
        ResolvedState {
            focusables: list,
            focused,
            states,
        }
    }

    /// Focus the nearest focusable ancestor of `hit` (pointer interaction).
    pub fn focus_from_pointer(&mut self, root: Element, hit: Element) {
        let list = focusables(root);
        if let Some(element) = nearest_focusable(&list, hit) {
            self.focused_path = path_of(root, element);
        }
        self.focus_visible = false;
    }

    /// Move keyboard focus by `delta` positions (wrapping). Keyboard focus
    /// turns on the focus-visible state.
    pub fn move_focus(&mut self, root: Element, delta: isize) {
        let list = focusables(root);
        if list.is_empty() {
            self.focused_path = None;
            return;
        }
        let len = list.len() as isize;
        let current = self
            .focused_path
            .as_ref()
            .and_then(|path| element_at(root, path))
            .and_then(|element| list.iter().position(|item| *item == element));
        let next = match current {
            Some(index) => (index as isize + delta).rem_euclid(len) as usize,
            None => {
                if delta >= 0 {
                    0
                } else {
                    (len - 1) as usize
                }
            }
        };
        self.focused_path = path_of(root, list[next]);
        self.focus_visible = true;
    }

    /// Record the element under the pointer, or `None` when it left the window.
    pub fn set_hover(&mut self, root: Element, hit: Option<Element>) {
        let next = hit.and_then(|element| path_of(root, element));
        if next != self.hovered_path {
            self.hovered_path = next;
        }
    }

    /// Record the element held down by the pointer, or `None` on release.
    pub fn set_pressed(&mut self, root: Element, hit: Option<Element>) {
        self.pressed_path = hit.and_then(|element| path_of(root, element));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zberg_core::{LayoutStyle, Role, Size, column, compute_layout, row};

    fn build_three() -> Element {
        let first = column()
            .style(LayoutStyle::new().size(100.0, 30.0))
            .role(Role::Button)
            .on_key(|_| false)
            .build();
        let second = column()
            .style(LayoutStyle::new().size(100.0, 30.0))
            .role(Role::Button)
            .on_key(|_| false)
            .build();
        let third = row()
            .style(LayoutStyle::new().size(100.0, 30.0))
            .role(Role::Button)
            .build();
        column()
            .style(LayoutStyle::new().size(200.0, 200.0))
            .child(first)
            .child(second)
            .child(third)
            .build()
    }

    fn layout(root: Element) -> Element {
        let mut engine = zberg_render::text_engine();
        compute_layout(root, Size::new(200.0, 200.0), &mut engine).expect("layout");
        root
    }

    #[test]
    fn path_round_trips_and_matches_parent_chain() {
        let root = build_three();
        let second = children(root)[1];
        let path = path_of(root, second).expect("path");
        assert_eq!(path, vec![1]);
        assert_eq!(element_at(root, &path), Some(second));
        assert_eq!(ancestor_chain(root, second), vec![second, root]);
        assert_eq!(nearest_focusable(&focusables(root), second), Some(second));
    }

    #[test]
    fn focus_survives_rebuild_and_sets_focus_visible_only_for_keyboard() {
        let mut state = InteractionState::default();
        let root = layout(build_three());
        // No focus yet: the first move lands on the first control.
        state.move_focus(root, 1);
        assert_eq!(state.resolve(root).focused, Some(children(root)[0]));
        state.move_focus(root, 1);
        let resolved = state.resolve(root);
        assert_eq!(resolved.focused, Some(children(root)[1]));
        assert!(
            resolved
                .states
                .contains(&(children(root)[1], State::FocusVisible))
        );
        assert_eq!(state.focused_path, Some(vec![1]));

        // Rebuild produces brand new Elements; the path still resolves.
        let rebuilt = layout(build_three());
        let resolved = state.resolve(rebuilt);
        assert_eq!(resolved.focused, Some(children(rebuilt)[1]));
        assert!(
            resolved
                .states
                .contains(&(children(rebuilt)[1], State::FocusVisible))
        );

        // Pointer focus on the third control turns focus-visible off.
        state.focus_from_pointer(rebuilt, children(rebuilt)[2]);
        let resolved = state.resolve(rebuilt);
        assert_eq!(resolved.focused, Some(children(rebuilt)[2]));
        assert!(
            !resolved
                .states
                .iter()
                .any(|(_, s)| *s == State::FocusVisible)
        );

        // Shift+Tab style negative move wraps.
        state.move_focus(rebuilt, 1);
        assert_eq!(state.resolve(rebuilt).focused, Some(children(rebuilt)[0]));
        state.move_focus(rebuilt, -1);
        assert_eq!(state.resolve(rebuilt).focused, Some(children(rebuilt)[2]));
    }

    #[test]
    fn focus_falls_back_when_target_disappears() {
        let mut state = InteractionState::default();
        let root = layout(build_three());
        state.move_focus(root, 1);
        state.move_focus(root, 2);
        assert_eq!(state.resolve(root).focused, Some(children(root)[2]));
        let smaller = column()
            .style(LayoutStyle::new().size(100.0, 100.0))
            .child(
                column()
                    .style(LayoutStyle::new().size(100.0, 30.0))
                    .role(Role::Button)
                    .build(),
            )
            .build();
        let resolved = state.resolve(smaller);
        assert_eq!(resolved.focused, Some(children(smaller)[0]));
        assert_eq!(state.focused_path, Some(vec![0]));
    }

    #[test]
    fn hover_and_press_apply_to_ancestor_chain() {
        let mut state = InteractionState::default();
        let root = layout(build_three());
        let second = children(root)[1];
        state.set_hover(root, Some(second));
        state.set_pressed(root, Some(second));
        let resolved = state.resolve(root);
        assert!(resolved.states.contains(&(second, State::Hover)));
        assert!(resolved.states.contains(&(root, State::Hover)));
        assert!(resolved.states.contains(&(second, State::Active)));
        state.set_hover(root, None);
        state.set_pressed(root, None);
        assert!(state.resolve(root).states.is_empty());
    }
}
