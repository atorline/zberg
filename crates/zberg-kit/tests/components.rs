//! Interaction and keyboard tests for every kit component.

use std::cell::Cell;
use std::rc::Rc;

use zberg_core::{
    Key, LayoutStyle, Size, a11y_tree, compute_layout, dispatch_click, dispatch_key, focusables,
    signal,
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

fn layout_in(root: zberg_core::Element, width: f32, height: f32) -> zberg_core::Element {
    let mut engine = zberg_render::text_engine();
    compute_layout(root, Size::new(width, height), &mut engine).expect("layout");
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
fn select_opens_popup_selects_by_keyboard_click_and_escape() {
    let selected = signal(0);
    let select = Select::new(&["Alpha", "Beta", "Gamma"], selected).label("Letter");
    let root = layout(column().child(select.view()).build());
    click(root);
    assert!(select.is_open(), "click opens the popup");
    assert_eq!(selected.get(), 0, "opening does not change the selection");

    // Rebuild with the popup open and click the third option.
    let root = layout(column().child(select.view()).build());
    let items = focusables(root);
    assert_eq!(items.len(), 4, "trigger plus three options");
    let option = items[3];
    let rect = zberg_core::absolute_rect(option).expect("option rect");
    assert!(dispatch_click(root, rect.x + 8.0, rect.y + 8.0));
    assert_eq!(selected.get(), 2);
    assert!(!select.is_open());

    // Keyboard: Down opens on the current selection, Up moves, Enter commits.
    let root = layout(column().child(select.view()).build());
    let trigger = focusables(root)[0];
    assert!(dispatch_key(trigger, Key::Down));
    assert!(select.is_open());
    assert!(dispatch_key(trigger, Key::Up));
    assert!(dispatch_key(trigger, Key::Enter));
    assert_eq!(selected.get(), 1);
    assert!(!select.is_open());

    // Escape closes without changing the selection.
    let root = layout(column().child(select.view()).build());
    let trigger = focusables(root)[0];
    assert!(dispatch_key(trigger, Key::Enter));
    assert!(select.is_open());
    assert!(dispatch_key(trigger, Key::Escape));
    assert!(!select.is_open());
    assert_eq!(selected.get(), 1);

    // Open popup is exposed in the accessibility tree.
    assert!(dispatch_key(trigger, Key::Down));
    let tree = a11y_tree(select.view());
    let combo = tree.find(Role::ComboBox, "Letter").expect("select");
    assert_eq!(combo.expanded, Some(true));
    let list = tree.find(Role::ListBox, "Letter options").expect("listbox");
    let options = list.find_all(Role::ListBoxOption);
    assert_eq!(options.len(), 3);
    assert!(options[1].selected);

    let locked = signal(0);
    let select = Select::new(&["A", "B"], locked).disabled(true);
    let root = layout(column().child(select.view()).build());
    assert!(!dispatch_click(root, 6.0, 6.0));
    assert!(!select.is_open());
    assert_eq!(locked.get(), 0);
    assert!(focusables(root).is_empty());
}

#[test]
fn select_popup_flips_above_when_below_overflows() {
    let selected = signal(0);
    let select = Select::new(&["One", "Two"], selected).label("Number");
    let build = || {
        let select = select.clone();
        column()
            .style(LayoutStyle::new().size(320.0, 150.0))
            .child(column().style(LayoutStyle::new().height(110.0)).build())
            .child(select.view())
            .build()
    };
    // The trigger sits near the bottom of a 150px viewport: the popup cannot
    // open below, so place_popover flips it above.
    let root = layout_in(build(), 320.0, 150.0);
    let trigger_rect = zberg_core::absolute_rect(focusables(root)[0]).expect("trigger");
    assert!(trigger_rect.y > 100.0);
    assert!(dispatch_click(
        root,
        trigger_rect.x + 8.0,
        trigger_rect.y + 8.0
    ));
    assert!(select.is_open());
    let root = layout_in(build(), 320.0, 150.0);
    let option = focusables(root)[1];
    let option_rect = zberg_core::absolute_rect(option).expect("option rect");
    assert!(
        option_rect.y + option_rect.height <= trigger_rect.y + 0.5,
        "popup should flip above the trigger: option y={}, trigger y={}",
        option_rect.y,
        trigger_rect.y
    );
    let rect = option_rect;
    assert!(dispatch_click(root, rect.x + 8.0, rect.y + 8.0));
    assert_eq!(selected.get(), 0);
    // Popup list panel and its border: clicking an option closed the popup.
    assert!(!select.is_open());

    // Near the top of a tall viewport the popup opens below the trigger.
    let selected = signal(0);
    let select = Select::new(&["One", "Two"], selected).label("Number");
    let build_top = || {
        let select = select.clone();
        column()
            .style(LayoutStyle::new().size(320.0, 400.0))
            .child(select.view())
            .build()
    };
    let root = layout_in(build_top(), 320.0, 400.0);
    let trigger_rect = zberg_core::absolute_rect(focusables(root)[0]).expect("trigger");
    click(root);
    let root = layout_in(build_top(), 320.0, 400.0);
    let option_rect = zberg_core::absolute_rect(focusables(root)[1]).expect("option");
    assert!(
        option_rect.y >= trigger_rect.y + trigger_rect.height - 0.5,
        "popup should open below the trigger: option y={}, trigger bottom={}",
        option_rect.y,
        trigger_rect.y + trigger_rect.height
    );
}

#[test]
fn combobox_types_opens_popup_accepts_and_cancels() {
    let selected = signal(0);
    let combo = Combobox::new(
        vec!["Apple".into(), "Banana".into(), "Cherry".into()],
        selected,
    )
    .label("Fruit");
    let root = layout(column().child(combo.view()).build());
    assert_eq!(combo.text(), "Apple");
    eprintln!(
        "combobox focusables: {:?}",
        focusables(root)
            .iter()
            .map(|e| (zberg_core::role_of(*e), zberg_core::absolute_rect(*e)))
            .collect::<Vec<_>>()
    );
    let input = focusables(root)[0];
    // Typing still edits the buffer; Down is not consumed by the input.
    assert!(dispatch_key(input, Key::Char('s')));
    assert_eq!(combo.text(), "Apples");
    assert!(dispatch_key(input, Key::Down));
    assert!(combo.is_open(), "Down opens the popup");
    assert_eq!(selected.get(), 0, "moving the highlight does not commit");

    // Rebuild open: input, toggle, then three options.
    let root = layout(column().child(combo.view()).build());
    let items = focusables(root);
    assert_eq!(items.len(), 5);
    let input = items[0];
    let tree = a11y_tree(combo.view());
    let field = tree.find(Role::ComboBox, "Fruit").expect("combobox");
    assert_eq!(field.expanded, Some(true));
    let list = tree.find(Role::ListBox, "Fruit options").expect("listbox");
    assert_eq!(list.find_all(Role::ListBoxOption).len(), 3);

    // Down/Up move the highlight (wrapping); Enter commits into the text field.
    assert!(dispatch_key(input, Key::Down));
    assert_eq!(selected.get(), 0, "highlight moves without committing");
    assert!(dispatch_key(input, Key::Up));
    assert!(dispatch_key(input, Key::Up));
    assert!(dispatch_key(input, Key::Enter));
    assert_eq!(selected.get(), 2);
    assert_eq!(combo.text(), "Cherry");
    assert!(!combo.is_open());

    // The toggle button opens via synthesized Enter; Escape closes.
    let root = layout(column().child(combo.view()).build());
    let toggle = focusables(root)[1];
    assert!(dispatch_key(toggle, Key::Enter));
    assert!(combo.is_open());
    let root = layout(column().child(combo.view()).build());
    let toggle = focusables(root)[1];
    assert!(dispatch_key(toggle, Key::Escape));
    assert!(!combo.is_open());

    // Clicking an option selects it.
    assert!(dispatch_key(toggle, Key::Space));
    assert!(combo.is_open());
    let root = layout(column().child(combo.view()).build());
    let option = focusables(root)[2];
    let rect = zberg_core::absolute_rect(option).expect("option rect");
    assert!(dispatch_click(root, rect.x + 8.0, rect.y + 8.0));
    assert_eq!(selected.get(), 0);
    assert_eq!(combo.text(), "Apple");
    assert!(!combo.is_open());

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
