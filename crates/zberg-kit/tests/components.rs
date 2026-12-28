//! Interaction and keyboard tests for every kit component.

use std::cell::Cell;
use std::rc::Rc;

use zberg_core::{
    Key, Size, a11y_tree, compute_layout, dispatch_click, dispatch_key, focusables, signal,
};
use zberg_core::{Role, column};
use zberg_kit::{
    Badge, Banner, Button, Checkbox, Combobox, ControlSize, Field, IconButton, Radio, Select,
    Switch, Tabs, TextArea, TextInput, Toast, Tone, Variant,
};

fn layout(root: zberg_core::Element) -> zberg_core::Element {
    let mut engine = zberg_render::text_engine();
    compute_layout(root, Size::new(480.0, 640.0), &mut engine).expect("layout");
    root
}

fn click(root: zberg_core::Element) {
    assert!(
        dispatch_click(root, 6.0, 6.0),
        "click should hit the root control"
    );
}

#[test]
fn button_activates_by_click_enter_and_space() {
    let hits = Rc::new(Cell::new(0));
    let counter = hits.clone();
    let button = Button::new("Save")
        .variant(Variant::Primary)
        .size(ControlSize::Md)
        .on_click(move || counter.set(counter.get() + 1))
        .view();
    let root = layout(column().child(button).build());
    click(root);
    assert_eq!(hits.get(), 1);
    let target = focusables(root)[0];
    assert!(dispatch_key(target, Key::Enter));
    assert!(dispatch_key(target, Key::Space));
    assert_eq!(hits.get(), 3);
}

#[test]
fn button_disabled_and_loading_block_activation() {
    let hits = Rc::new(Cell::new(0));
    let counter = hits.clone();
    let disabled = Button::new("Save")
        .disabled(true)
        .on_click(move || counter.set(counter.get() + 1))
        .view();
    let root = layout(column().child(disabled).build());
    assert!(!dispatch_click(root, 6.0, 6.0));
    assert!(
        focusables(root).is_empty(),
        "disabled button is not focusable"
    );
    assert_eq!(hits.get(), 0);
    let tree = a11y_tree(root);
    let node = tree.find(Role::Button, "Save").expect("button node");
    assert!(node.disabled);

    let hits = Rc::new(Cell::new(0));
    let counter = hits.clone();
    let loading = Button::new("Save")
        .loading(true)
        .on_click(move || counter.set(counter.get() + 1))
        .view();
    let root = layout(column().child(loading).build());
    click(root);
    let target = focusables(root)[0];
    assert!(
        dispatch_key(target, Key::Enter),
        "loading button consumes the key"
    );
    assert_eq!(hits.get(), 0, "loading blocks activation");
    let node = a11y_tree(root);
    assert!(node.find(Role::Button, "Save").expect("button").busy);
}

#[test]
fn icon_button_has_accessible_name() {
    let hits = Rc::new(Cell::new(0));
    let counter = hits.clone();
    let icon = IconButton::new("...", "More actions")
        .on_click(move || counter.set(counter.get() + 1))
        .view();
    let root = layout(column().child(icon).build());
    click(root);
    let target = focusables(root)[0];
    assert!(dispatch_key(target, Key::Space));
    assert_eq!(hits.get(), 2);
    let tree = a11y_tree(root);
    assert!(tree.find(Role::Button, "More actions").is_some());
}

#[test]
fn text_input_types_edits_and_respects_disabled() {
    let input = TextInput::new("hi").label("Name").required(true);
    let root = layout(column().child(input.view()).build());
    let target = focusables(root)[0];
    assert!(dispatch_key(target, Key::Char('!')));
    assert!(dispatch_key(target, Key::Space));
    assert_eq!(input.text(), "hi! ");
    assert!(dispatch_key(target, Key::SelectLeft));
    assert!(dispatch_key(target, Key::Backspace));
    assert_eq!(input.text(), "hi!");
    // Accessibility state is read when the view is rebuilt.
    let tree = a11y_tree(input.view());
    assert_eq!(tree.role, Role::TextInput);
    assert_eq!(tree.name, "Name");
    assert_eq!(tree.value.as_deref(), Some("hi!"));
    assert!(tree.required);

    let disabled = TextInput::new("locked").label("Locked").disabled(true);
    let root = layout(column().child(disabled.view()).build());
    assert!(focusables(root).is_empty());
    assert_eq!(disabled.text(), "locked");
    let tree = a11y_tree(disabled.view());
    assert_eq!(tree.role, Role::TextInput);
    assert!(tree.disabled);
}

#[test]
fn text_input_invalid_and_placeholder_semantics() {
    let input = TextInput::new("")
        .label("Email")
        .placeholder("you@example.com")
        .invalid(true);
    let root = layout(column().child(input.view()).build());
    let tree = a11y_tree(root);
    let node = tree.find(Role::TextInput, "Email").expect("node");
    assert!(node.invalid);
    assert_eq!(node.value.as_deref(), Some(""));
}

#[test]
fn text_area_inserts_newlines() {
    let area = TextArea::new("one").label("Notes");
    let root = layout(column().child(area.view()).build());
    let target = focusables(root)[0];
    assert!(dispatch_key(target, Key::Enter));
    assert!(dispatch_key(target, Key::Char('t')));
    assert!(dispatch_key(target, Key::Char('w')));
    assert!(dispatch_key(target, Key::Char('o')));
    assert_eq!(area.text(), "one\ntwo");
    let tree = a11y_tree(area.view());
    assert_eq!(tree.role, Role::MultilineTextInput);
    assert_eq!(tree.name, "Notes");
    // Enter is not swallowed on a single-line input.
    let single = TextInput::new("x");
    let root = layout(column().child(single.view()).build());
    assert!(!dispatch_key(focusables(root)[0], Key::Enter));
}

#[test]
fn checkbox_click_and_keyboard_toggle() {
    let checked = signal(false);
    let root = layout(
        column()
            .child(Checkbox::new("Accept terms", checked).view())
            .build(),
    );
    click(root);
    assert!(checked.get());
    let target = focusables(root)[0];
    assert!(dispatch_key(target, Key::Space));
    assert!(!checked.get());
    assert!(dispatch_key(target, Key::Enter));
    assert!(checked.get());
    let tree = a11y_tree(
        column()
            .child(Checkbox::new("Accept terms", checked).view())
            .build(),
    );
    let node = tree.find(Role::CheckBox, "Accept terms").expect("checkbox");
    assert_eq!(node.checked, Some(true));

    let locked = signal(true);
    let root = layout(
        column()
            .child(Checkbox::new("Locked", locked).disabled(true).view())
            .build(),
    );
    assert!(!dispatch_click(root, 6.0, 6.0));
    assert!(locked.get());
    assert!(focusables(root).is_empty());
}

#[test]
fn switch_toggles_and_reports_checked() {
    let on = signal(false);
    let root = layout(
        column()
            .child(Switch::new("Notifications", on).view())
            .build(),
    );
    click(root);
    assert!(on.get());
    let tree = a11y_tree(Switch::new("Notifications", on).view());
    assert_eq!(tree.role, Role::Switch);
    assert_eq!(tree.checked, Some(true));
    let target = focusables(root)[0];
    assert!(dispatch_key(target, Key::Enter));
    assert!(!on.get());

    let locked = signal(false);
    let root = layout(
        column()
            .child(Switch::new("Locked", locked).disabled(true).view())
            .build(),
    );
    assert!(!dispatch_click(root, 6.0, 6.0));
    assert!(focusables(root).is_empty());
}

#[test]
fn radio_selects_by_click_and_arrows() {
    let selected = signal(0);
    let radio = Radio::new(&["Small", "Medium", "Large"], selected).label("Size");
    let root = layout(column().child(radio.view()).build());
    // Click the third option (height 28 each, gap 1px): y = 2*29 + 6.
    assert!(dispatch_click(root, 6.0, 64.0));
    assert_eq!(selected.get(), 2);
    // Focus an option; arrows bubble to the group.
    let target = focusables(root)[1];
    assert!(dispatch_key(target, Key::Down));
    assert_eq!(selected.get(), 0);
    assert!(dispatch_key(target, Key::Up));
    assert_eq!(selected.get(), 2);
    assert!(dispatch_key(target, Key::Left));
    assert_eq!(selected.get(), 1);
    assert!(dispatch_key(target, Key::Home));
    assert_eq!(selected.get(), 0);
    assert!(dispatch_key(target, Key::End));
    assert_eq!(selected.get(), 2);
    let tree = a11y_tree(
        Radio::new(&["Small", "Medium", "Large"], selected)
            .label("Size")
            .view(),
    );
    let group = tree.find(Role::RadioGroup, "Size").expect("group");
    let options = group.find_all(Role::RadioButton);
    assert_eq!(options.len(), 3);
    assert!(options[2].checked == Some(true));
    assert!(options[0].checked == Some(false));
}

#[test]
fn radio_disabled_ignores_input() {
    let selected = signal(1);
    let radio = Radio::new(&["A", "B"], selected).disabled(true);
    let root = layout(column().child(radio.view()).build());
    assert!(!dispatch_click(root, 6.0, 6.0));
    assert!(focusables(root).is_empty());
    assert_eq!(selected.get(), 1);
}

#[test]
fn select_cycles_with_click_and_keys() {
    let selected = signal(0);
    let select = Select::new(&["Alpha", "Beta", "Gamma"], selected).label("Letter");
    let root = layout(column().child(select.view()).build());
    click(root);
    assert_eq!(selected.get(), 1);
    let target = focusables(root)[0];
    assert!(dispatch_key(target, Key::Down));
    assert_eq!(selected.get(), 2);
    assert!(dispatch_key(target, Key::Up));
    assert_eq!(selected.get(), 1);
    assert!(dispatch_key(target, Key::Home));
    assert_eq!(selected.get(), 0);
    assert!(dispatch_key(target, Key::End));
    assert_eq!(selected.get(), 2);
    let tree = a11y_tree(select.view());
    assert_eq!(tree.role, Role::ComboBox);
    assert_eq!(tree.name, "Letter");
    assert_eq!(tree.value.as_deref(), Some("Gamma"));
    assert_eq!(tree.expanded, Some(false));

    let locked = signal(0);
    let root = layout(
        column()
            .child(Select::new(&["A", "B"], locked).disabled(true).view())
            .build(),
    );
    assert!(!dispatch_click(root, 6.0, 6.0));
    assert_eq!(locked.get(), 0);
}

#[test]
fn combobox_types_and_steps_through_options() {
    let selected = signal(0);
    let combo = Combobox::new(
        vec!["Apple".into(), "Banana".into(), "Cherry".into()],
        selected,
    )
    .label("Fruit");
    let root = layout(column().child(combo.view()).build());
    assert_eq!(combo.text(), "Apple");
    // The input is focused first; Down/Up step options.
    let input = focusables(root)[0];
    assert!(dispatch_key(input, Key::Down));
    assert_eq!(selected.get(), 1);
    assert_eq!(combo.text(), "Banana");
    assert!(dispatch_key(input, Key::Up));
    assert_eq!(combo.text(), "Apple");
    // Typing still edits the buffer.
    assert!(dispatch_key(input, Key::Char('s')));
    assert_eq!(combo.text(), "Apples");
    // The toggle button cycles through options via the Button role.
    let toggle = focusables(root)[1];
    assert!(dispatch_key(toggle, Key::Enter));
    assert_eq!(selected.get(), 1);
    assert_eq!(combo.text(), "Banana");
    let tree = a11y_tree(combo.view());
    let node = tree.find(Role::ComboBox, "Fruit").expect("combobox");
    assert_eq!(node.value.as_deref(), Some("Banana"));
    assert!(tree.find(Role::Button, "Fruit options").is_some());

    let locked = signal(0);
    let combo = Combobox::new(vec!["A".into(), "B".into()], locked)
        .label("Locked")
        .disabled(true);
    let root = layout(column().child(combo.view()).build());
    assert!(focusables(root).is_empty());
    assert_eq!(combo.text(), "A");
}

#[test]
fn field_renders_label_hint_error_and_semantics() {
    let input = TextInput::new("").label("Email").invalid(true);
    let field = Field::new("Email", input.view())
        .hint("We never share it")
        .error("Email is required")
        .required(true);
    let root = layout(column().child(field.view()).build());
    let tree = a11y_tree(root);
    let group = tree.find(Role::Group, "Email").expect("field group");
    assert!(group.required);
    assert!(group.invalid);
    assert!(group.find(Role::TextInput, "Email").is_some());
    assert!(group.find(Role::Label, "We never share it").is_some());
    assert!(group.find(Role::Label, "Email is required").is_some());
}

#[test]
fn banner_badge_avatar_toast_roles() {
    let info = Banner::new(Tone::Info, "Synced").title("Status");
    let danger = Banner::new(Tone::Danger, "Failed");
    let root = layout(column().child(info.view()).child(danger.view()).build());
    let tree = a11y_tree(root);
    assert!(tree.find(Role::Status, "Synced").is_some());
    assert!(tree.find(Role::Alert, "Failed").is_some());

    let badge = Badge::new("New").tone(Tone::Success).view();
    let tree = a11y_tree(layout(column().child(badge).build()));
    assert!(tree.find(Role::Label, "New").is_some());

    let avatar = zberg_kit::Avatar::new("AT").label("Atorline Team").view();
    let tree = a11y_tree(layout(column().child(avatar).build()));
    assert!(tree.find(Role::Image, "Atorline Team").is_some());

    let toast = Toast::new(Tone::Success, "Saved").view();
    let tree = a11y_tree(layout(column().child(toast).build()));
    assert!(tree.find(Role::Status, "Saved").is_some());
    let toast = Toast::new(Tone::Warning, "Unsaved changes").view();
    let tree = a11y_tree(layout(column().child(toast).build()));
    assert!(tree.find(Role::Alert, "Unsaved changes").is_some());
}

#[test]
fn tabs_select_by_click_and_arrow_keys() {
    let selected = signal(0);
    let tabs = Tabs::new(&["Overview", "Activity", "Settings"], selected);
    let root = layout(column().child(tabs.view()).build());
    click(root);
    assert_eq!(
        selected.get(),
        0,
        "clicking the strip container does nothing"
    );
    // Tabs: TabList (focusable), then three tabs. Click the second tab: x = 8+81+4+6?
    // Use the tab element's absolute rect for a deterministic click.
    let nodes = {
        let tree = a11y_tree(root);
        tree.find_all(Role::Tab).len()
    };
    assert_eq!(nodes, 3);
    let tab_nodes = focusables(root);
    // tab_nodes[0] is the TabList; [1..] are tabs.
    let second = tab_nodes[2];
    let rect = zberg_core::absolute_rect(second).expect("tab rect");
    assert!(dispatch_click(root, rect.x + 4.0, rect.y + 4.0));
    assert_eq!(selected.get(), 1);
    // Arrows on a focused tab bubble to the TabList handler.
    assert!(dispatch_key(second, Key::Right));
    assert_eq!(selected.get(), 2);
    assert!(dispatch_key(second, Key::Right));
    assert_eq!(selected.get(), 0);
    assert!(dispatch_key(second, Key::Left));
    assert_eq!(selected.get(), 2);
    assert!(dispatch_key(second, Key::Home));
    assert_eq!(selected.get(), 0);
    assert!(dispatch_key(second, Key::End));
    assert_eq!(selected.get(), 2);
    let tree = a11y_tree(tabs.view());
    let tabs = tree.find(Role::TabList, "Tabs").expect("tab list");
    let items = tabs.find_all(Role::Tab);
    assert!(items[2].selected);
    assert!(!items[0].selected);
}
