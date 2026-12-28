//! Toggles, radio group, select, and tabs.

use zberg_core::{Element, Key, LayoutStyle, Role, Signal, column, row, text};

use crate::{STATE_CLASSES, centered_row, dimmed};

/// Checkbox row. Click, Space, or Enter toggles.
pub struct Checkbox {
    label: String,
    checked: Signal<bool>,
    disabled: bool,
}

impl Checkbox {
    pub fn new(label: impl Into<String>, checked: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            checked,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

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
    pub fn new(label: impl Into<String>, on: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            on,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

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
    pub fn new(options: &[&str], selected: Signal<usize>) -> Self {
        Self {
            options: options.iter().map(|option| (*option).to_string()).collect(),
            selected,
            label: String::new(),
            disabled: false,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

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

/// Closed select control. Click, Enter, Space, Down, or Right selects the next
/// option; Up or Left selects the previous one; Home/End jump to the ends.
/// Options are cycled in place; a popup layer is M7b.
pub struct Select {
    options: Vec<String>,
    selected: Signal<usize>,
    label: String,
    disabled: bool,
}

impl Select {
    pub fn new(options: &[&str], selected: Signal<usize>) -> Self {
        Self {
            options: options.iter().map(|option| (*option).to_string()).collect(),
            selected,
            label: String::new(),
            disabled: false,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn view(&self) -> Element {
        let count = self.options.len().max(1);
        let disabled = self.disabled;
        let selected = self.selected;
        let current = selected.get().min(self.options.len().saturating_sub(1));
        let display = self.options.get(current).cloned().unwrap_or_default();
        let name = if self.label.is_empty() {
            "Select".to_string()
        } else {
            self.label.clone()
        };
        centered_row(36.0)
            .class(&format!(
                "bg-surface-raised text-default border border-strong rounded-md px-3 hover:bg-surface-hover {STATE_CLASSES}{}",
                dimmed(disabled)
            ))
            .role(Role::ComboBox)
            .aria_label(name)
            .aria_value(display.clone())
            .aria_expanded(false)
            .aria_disabled(disabled)
            .disabled(disabled)
            .on_click(move || {
                if !disabled {
                    selected.update(|value| *value = (*value + 1) % count);
                }
            })
            .on_key(move |key| {
                if disabled {
                    return false;
                }
                match key {
                    Key::Enter | Key::Space | Key::Down | Key::Right => {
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
            })
            .child(text(format!("{display} v")))
            .build()
    }
}

/// Tab strip. Click selects; Left/Right/Home/End move the selection on the
/// focused strip. Each tab is focusable and exposes `selected`.
pub struct Tabs {
    labels: Vec<String>,
    selected: Signal<usize>,
}

impl Tabs {
    pub fn new(labels: &[&str], selected: Signal<usize>) -> Self {
        Self {
            labels: labels.iter().map(|label| (*label).to_string()).collect(),
            selected,
        }
    }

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
