//! Toggles, radio group, select, and tabs.

use std::cell::Cell;
use std::rc::Rc;

use zberg_core::{Element, Key, LayoutStyle, Role, Signal, column, portal_at, row, signal, text};

use crate::{STATE_CLASSES, centered_row, dimmed};

/// Checkbox row. Click, Space, or Enter toggles.
pub struct Checkbox {
    label: String,
    checked: Signal<bool>,
    disabled: bool,
}

impl Checkbox {
    /// Create a checkbox bound to a boolean signal.
    pub fn new(label: impl Into<String>, checked: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            checked,
            disabled: false,
        }
    }

    /// Enable or disable the checkbox.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Build the checkbox element.
    pub fn view(&self) -> Element {
        let is_checked = self.checked.get();
        let disabled = self.disabled;
        let checked = self.checked;
        let toggle = move || {
            if !disabled {
                checked.update(|value| *value = !*value);
            }
        };
        let row_class = if is_checked {
            "bg-surface-active rounded-md px-2 gap-2 border border-strong"
        } else {
            "bg-surface-raised rounded-md px-2 gap-2 border border-strong"
        };
        let marker = if is_checked {
            row()
                .style(LayoutStyle::new().size(16.0, 16.0))
                .class(&format!(
                    "bg-accent text-accent-fg rounded-sm border border-accent {STATE_CLASSES}"
                ))
                .child(text("x"))
                .build()
        } else {
            row()
                .style(LayoutStyle::new().size(16.0, 16.0))
                .class("bg-surface border border-strong rounded-sm")
                .build()
        };
        centered_row(28.0)
            .class(&format!(
                "{row_class} text-default {STATE_CLASSES}{}",
                dimmed(disabled)
            ))
            .role(Role::CheckBox)
            .aria_label(self.label.clone())
            .aria_checked(is_checked)
            .aria_disabled(disabled)
            .disabled(disabled)
            .on_click(toggle)
            .on_key(move |key| match key {
                Key::Space | Key::Enter => {
                    toggle();
                    true
                }
                _ => false,
            })
            .child(marker)
            .child(text(self.label.clone()))
            .build()
    }
}

/// Switch row. Click, Space, or Enter toggles.
pub struct Switch {
    label: String,
    on: Signal<bool>,
    disabled: bool,
}

impl Switch {
    /// Create a switch bound to a boolean signal.
    pub fn new(label: impl Into<String>, on: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            on,
            disabled: false,
        }
    }

    /// Enable or disable the switch.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Build the switch element.
    pub fn view(&self) -> Element {
        let is_on = self.on.get();
        let disabled = self.disabled;
        let on = self.on;
        let toggle = move || {
            if !disabled {
                on.update(|value| *value = !*value);
            }
        };
        let fill = if is_on {
            "bg-accent text-accent-fg border border-accent"
        } else {
            "bg-surface-raised text-default border border-strong"
        };
        let marker = if is_on { "[on]" } else { "[off]" };
        centered_row(28.0)
            .class(&format!(
                "{fill} rounded-md px-2 gap-2 {STATE_CLASSES}{}",
                dimmed(disabled)
            ))
            .role(Role::Switch)
            .aria_label(self.label.clone())
            .aria_checked(is_on)
            .aria_disabled(disabled)
            .disabled(disabled)
            .on_click(toggle)
            .on_key(move |key| match key {
                Key::Space | Key::Enter => {
                    toggle();
                    true
                }
                _ => false,
            })
            .child(text(marker))
            .child(text(self.label.clone()))
            .build()
    }
}

/// Radio group. Click selects; Up/Down/Left/Right move the selection, Home/End
/// jump to the ends. Each option is focusable and exposes `checked`.
pub struct Radio {
    options: Vec<String>,
    selected: Signal<usize>,
    label: String,
    disabled: bool,
}

impl Radio {
    /// Create a radio group over `options` bound to the selected index.
    pub fn new(options: &[&str], selected: Signal<usize>) -> Self {
        Self {
            options: options.iter().map(|option| (*option).to_string()).collect(),
            selected,
            label: String::new(),
            disabled: false,
        }
    }

    /// Set the accessible name of the group.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Enable or disable the whole group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Build the radio group element.
    pub fn view(&self) -> Element {
        let count = self.options.len().max(1);
        let disabled = self.disabled;
        let selected = self.selected;
        let current = selected.get();
        let mut group = column()
            .class("gap-1")
            .role(Role::RadioGroup)
            .aria_label(if self.label.is_empty() {
                "Options".to_string()
            } else {
                self.label.clone()
            })
            .aria_disabled(disabled)
            .disabled(disabled)
            .on_key(move |key| {
                if disabled {
                    return false;
                }
                match key {
                    Key::Down | Key::Right => {
                        selected.update(|value| *value = (*value + 1) % count);
                        true
                    }
                    Key::Up | Key::Left => {
                        selected.update(|value| *value = (*value + count - 1) % count);
                        true
                    }
                    Key::Home => {
                        selected.set(0);
                        true
                    }
                    Key::End => {
                        selected.set(count - 1);
                        true
                    }
                    _ => false,
                }
            });
        for (index, option) in self.options.iter().enumerate() {
            let is_selected = current == index;
            let fill = if is_selected {
                "bg-surface-active text-default border border-accent"
            } else {
                "bg-surface-raised text-muted border border-strong"
            };
            let marker = if is_selected { "(o)" } else { "( )" };
            let selected = self.selected;
            let option_node = centered_row(28.0)
                .class(&format!(
                    "{fill} rounded-md px-2 gap-2 {STATE_CLASSES}{}",
                    dimmed(disabled)
                ))
                .role(Role::RadioButton)
                .aria_label(option.clone())
                .aria_checked(is_selected)
                .aria_disabled(disabled)
                .disabled(disabled)
                .on_click(move || {
                    if !disabled {
                        selected.set(index);
                    }
                })
                .on_key(move |key| match key {
                    Key::Enter | Key::Space => {
                        if !disabled {
                            selected.set(index);
                        }
                        true
                    }
                    _ => false,
                })
                .child(text(format!("{marker} {option}")))
                .build();
            group = group.child(option_node);
        }
        group.build()
    }
}

/// Select control with an anchored popup list. Click, Enter, Space, Down, or
/// Up opens the popup; Up/Down/Home/End move the highlight; Enter or Space
/// selects the highlighted option; Escape closes. Clicking an option selects
/// it. Placement comes from `zberg_headless::place_popover` and flips above
/// the trigger when there is no room below.
///
/// Construct the handle once (outside the per-frame build closure): open and
/// placement state live in signals owned by the constructor's scope.
#[derive(Clone)]
pub struct Select {
    options: Vec<String>,
    selected: Signal<usize>,
    open: Signal<bool>,
    highlight: Signal<usize>,
    inset: Signal<(f32, f32)>,
    size: Signal<(f32, f32)>,
    anchor: Rc<Cell<Option<Element>>>,
    label: String,
    disabled: bool,
}

impl Select {
    /// Create a select control over `options` bound to the selected index.
    pub fn new(options: &[&str], selected: Signal<usize>) -> Self {
        let options: Vec<String> = options.iter().map(|option| (*option).to_string()).collect();
        let highlight = selected.get().min(options.len().saturating_sub(1));
        Self {
            options,
            selected,
            open: signal(false),
            highlight: signal(highlight),
            inset: signal((0.0, 0.0)),
            size: signal((160.0, 0.0)),
            anchor: Rc::new(Cell::new(None)),
            label: String::new(),
            disabled: false,
        }
    }

    /// Set the accessible name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Enable or disable the select.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the option popup is open.
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// Close the popup without changing the selection.
    pub fn close(&self) {
        self.open.set(false);
    }

    /// Build the select trigger and, while open, its popup layer.
    pub fn view(&self) -> Element {
        use crate::popup::{POPUP_ROW_HEIGHT, popup_inset, popup_size};
        let count = self.options.len().max(1);
        let disabled = self.disabled;
        let selected = self.selected;
        let open = self.open;
        let highlight = self.highlight;
        let is_open = open.get();
        let current = selected.get().min(self.options.len().saturating_sub(1));
        let marked = highlight.get().min(self.options.len().saturating_sub(1));
        let display = self.options.get(current).cloned().unwrap_or_default();
        let name = if self.label.is_empty() {
            "Select".to_string()
        } else {
            self.label.clone()
        };

        let anchor = self.anchor.clone();
        let inset = self.inset;
        let size = self.size;
        let rows = self.options.len();
        let open_popup = Rc::new(move |index: usize| {
            if let Some(trigger) = anchor.get() {
                let computed = popup_size(trigger, rows, 160.0);
                size.set(computed);
                inset.set(popup_inset(trigger, computed));
            }
            highlight.set(index);
            open.set(true);
        });

        let open_popup_click = open_popup.clone();
        let trigger = centered_row(36.0)
            .class(&format!(
                "bg-surface-raised text-default border border-strong rounded-md px-3 hover:bg-surface-hover {STATE_CLASSES}{}",
                dimmed(disabled)
            ))
            .role(Role::ComboBox)
            .aria_label(name.clone())
            .aria_value(display.clone())
            .aria_expanded(is_open)
            .aria_disabled(disabled)
            .disabled(disabled)
            .on_click(move || {
                if disabled {
                    return;
                }
                if open.get() {
                    open.set(false);
                } else {
                    open_popup_click(selected.get().min(rows.saturating_sub(1)));
                }
            })
            .child(text(format!("{display} v")))
            .build();
        self.anchor.set(Some(trigger));

        let open_popup_key = open_popup;
        let wrapper_key = move |key: Key| {
            if disabled {
                return false;
            }
            let is_open = open.get();
            let len = count;
            match key {
                Key::Enter | Key::Space | Key::Down | Key::Up if !is_open => {
                    open_popup_key(selected.get().min(len - 1));
                    true
                }
                Key::Escape if is_open => {
                    open.set(false);
                    true
                }
                Key::Down if is_open => {
                    highlight.update(|value| *value = (*value + 1) % len);
                    true
                }
                Key::Up if is_open => {
                    highlight.update(|value| *value = (*value + len - 1) % len);
                    true
                }
                Key::Home if is_open => {
                    highlight.set(0);
                    true
                }
                Key::End if is_open => {
                    highlight.set(len - 1);
                    true
                }
                Key::Enter | Key::Space if is_open => {
                    selected.set(highlight.get().min(len - 1));
                    open.set(false);
                    true
                }
                _ => false,
            }
        };

        let mut wrapper = column()
            .disabled(disabled)
            .focusable(false)
            .on_key(wrapper_key)
            .child(trigger);
        if is_open {
            let (popup_w, popup_h) = size.get();
            let mut list = column()
                .style(LayoutStyle::new().width(popup_w).height(popup_h))
                .class(
                    "bg-surface-raised border border-strong rounded-md p-1 gap-1 overflow-hidden",
                )
                .role(Role::ListBox)
                .aria_label(format!("{name} options"));
            for (index, option) in self.options.iter().enumerate() {
                let is_selected = current == index;
                let is_marked = marked == index;
                let fill = if is_selected {
                    "bg-accent text-accent-fg"
                } else if is_marked {
                    "bg-surface-active text-default"
                } else {
                    "text-default"
                };
                let selected = self.selected;
                let open = self.open;
                let highlight = self.highlight;
                let option_node = row()
                    .style(LayoutStyle::new().height(POPUP_ROW_HEIGHT))
                    .class(&format!("{fill} rounded-sm px-2"))
                    .role(Role::ListBoxOption)
                    .aria_label(option.clone())
                    .aria_selected(is_selected)
                    .on_click(move || {
                        selected.set(index);
                        highlight.set(index);
                        open.set(false);
                    })
                    .on_key(move |key| match key {
                        Key::Enter | Key::Space => {
                            selected.set(index);
                            highlight.set(index);
                            open.set(false);
                            true
                        }
                        _ => false,
                    })
                    .child(text(option.clone()))
                    .build();
                list = list.child(option_node);
            }
            let (dx, dy) = inset.get();
            wrapper = wrapper.child(portal_at(list.build(), dx, dy));
        }
        wrapper.build()
    }
}

/// Tab strip. Click selects; Left/Right/Home/End move the selection on the
/// focused strip. Each tab is focusable and exposes `selected`.
pub struct Tabs {
    labels: Vec<String>,
    selected: Signal<usize>,
}

impl Tabs {
    /// Create a tab strip over `labels` bound to the selected index.
    pub fn new(labels: &[&str], selected: Signal<usize>) -> Self {
        Self {
            labels: labels.iter().map(|label| (*label).to_string()).collect(),
            selected,
        }
    }

    /// Build the tab strip element.
    pub fn view(&self) -> Element {
        let count = self.labels.len().max(1);
        let selected = self.selected;
        let current = selected.get();
        let mut bar = row().style(LayoutStyle::new().height(36.0)).class("gap-1");
        for (index, label) in self.labels.iter().enumerate() {
            let is_selected = current == index;
            let fill = if is_selected {
                "bg-accent text-accent-fg border border-accent"
            } else {
                "bg-surface-raised text-muted border border-strong"
            };
            let selected = self.selected;
            let tab = centered_row(36.0)
                .class(&format!("{fill} rounded-md px-3 {STATE_CLASSES}"))
                .role(Role::Tab)
                .aria_label(label.clone())
                .aria_selected(is_selected)
                .on_click(move || selected.set(index))
                .on_key(move |key| match key {
                    Key::Enter | Key::Space => {
                        selected.set(index);
                        true
                    }
                    _ => false,
                })
                .child(text(label.clone()))
                .build();
            bar = bar.child(tab);
        }
        column()
            .class("gap-1")
            .role(Role::TabList)
            .aria_label("Tabs")
            .on_key(move |key| match key {
                Key::Right => {
                    selected.update(|value| *value = (*value + 1) % count);
                    true
                }
                Key::Left => {
                    selected.update(|value| *value = (*value + count - 1) % count);
                    true
                }
                Key::Home => {
                    selected.set(0);
                    true
                }
                Key::End => {
                    selected.set(count - 1);
                    true
                }
                _ => false,
            })
            .child(bar.build())
            .build()
    }
}
