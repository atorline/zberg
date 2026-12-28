//! Text entry: single-line input, multi-line area, and editable combobox.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use zberg_core::{
    Element, Key, LayoutStyle, Role, Signal, TextEdit, column, handle_text_input_key, row, signal,
    text, text_input_display,
};

use crate::{STATE_CLASSES, dimmed};

#[derive(Clone, Default)]
struct InputProps {
    label: String,
    placeholder: String,
    disabled: bool,
    invalid: bool,
    required: bool,
}

fn input_classes(props: &InputProps, multiline: bool) -> String {
    let border = if props.invalid {
        "border-danger"
    } else {
        "border-strong"
    };
    let fill = if props.disabled {
        "bg-surface text-muted"
    } else {
        "bg-surface-raised text-default"
    };
    if multiline {
        format!("{fill} border {border} rounded-md px-2 py-2 {STATE_CLASSES}")
    } else {
        format!("{fill} border {border} rounded-md px-2 {STATE_CLASSES}")
    }
}

fn input_view(edit: &Rc<RefCell<TextEdit>>, props: &InputProps, multiline: bool) -> Element {
    use zberg_core::Align;
    let name = if !props.label.is_empty() {
        props.label.clone()
    } else if !props.placeholder.is_empty() {
        props.placeholder.clone()
    } else if multiline {
        "Text area".to_string()
    } else {
        "Text input".to_string()
    };
    let value = edit.borrow().text().to_owned();
    let classes = input_classes(props, multiline);
    let disabled = props.disabled;
    let state = edit.clone();
    let content = if value.is_empty() && !props.placeholder.is_empty() {
        column()
            .class("text-muted")
            .child(text(props.placeholder.clone()))
            .build()
    } else {
        text(text_input_display(edit))
    };
    let role = if multiline {
        Role::MultilineTextInput
    } else {
        Role::TextInput
    };
    let build = if multiline {
        column().style(LayoutStyle::new().height(96.0))
    } else {
        row().style(LayoutStyle::new().height(32.0).align_items(Align::Center))
    };
    build
        .class(&classes)
        .role(role)
        .aria_label(name)
        .aria_value(value)
        .aria_disabled(disabled)
        .aria_required(props.required)
        .aria_invalid(props.invalid)
        .disabled(disabled)
        .on_key(move |key| {
            if disabled {
                return false;
            }
            handle_text_input_key(&mut state.borrow_mut(), key, multiline)
        })
        .child(content)
        .build()
}

/// Single-line text input with label, placeholder, and validation state.
#[derive(Clone)]
pub struct TextInput {
    edit: Rc<RefCell<TextEdit>>,
    props: InputProps,
}

impl TextInput {
    /// Create a single-line input with initial text.
    pub fn new(initial: &str) -> Self {
        Self {
            edit: Rc::new(RefCell::new(TextEdit::with_text(initial))),
            props: InputProps::default(),
        }
    }

    /// Set the accessible name (and name of the enclosing field).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.props.label = label.into();
        self
    }

    /// Set placeholder text shown while the buffer is empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.props.placeholder = placeholder.into();
        self
    }

    /// Enable or disable editing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.props.disabled = disabled;
        self
    }

    /// Mark the value invalid (danger border and `aria_invalid`).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.props.invalid = invalid;
        self
    }

    /// Mark the input required.
    pub fn required(mut self, required: bool) -> Self {
        self.props.required = required;
        self
    }

    /// Current buffer contents.
    pub fn text(&self) -> String {
        self.edit.borrow().text().to_owned()
    }

    /// Replace the buffer and move the cursor to the end.
    pub fn set_text(&self, value: &str) {
        *self.edit.borrow_mut() = TextEdit::with_text(value);
    }

    /// Build the input element.
    pub fn view(&self) -> Element {
        input_view(&self.edit, &self.props, false)
    }
}

/// Multi-line text area. Enter inserts a newline.
#[derive(Clone)]
pub struct TextArea {
    edit: Rc<RefCell<TextEdit>>,
    props: InputProps,
}

impl TextArea {
    /// Create a multi-line input with initial text.
    pub fn new(initial: &str) -> Self {
        Self {
            edit: Rc::new(RefCell::new(TextEdit::with_text(initial))),
            props: InputProps::default(),
        }
    }

    /// Set the accessible name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.props.label = label.into();
        self
    }

    /// Set placeholder text shown while the buffer is empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.props.placeholder = placeholder.into();
        self
    }

    /// Enable or disable editing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.props.disabled = disabled;
        self
    }

    /// Mark the value invalid.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.props.invalid = invalid;
        self
    }

    /// Mark the text area required.
    pub fn required(mut self, required: bool) -> Self {
        self.props.required = required;
        self
    }

    /// Current buffer contents.
    pub fn text(&self) -> String {
        self.edit.borrow().text().to_owned()
    }

    /// Replace the buffer and move the cursor to the end.
    pub fn set_text(&self, value: &str) {
        *self.edit.borrow_mut() = TextEdit::with_text(value);
    }

    /// Build the text area element.
    pub fn view(&self) -> Element {
        input_view(&self.edit, &self.props, true)
    }
}

/// Editable combobox: type freely, or open the anchored option list with
/// Down, Up, or the toggle button. While open, Down/Up move the highlight,
/// Enter accepts the highlighted option into the field, Escape closes, and
/// clicking an option selects it. Placement comes from
/// `zberg_headless::place_popover`.
///
/// Construct the handle once (outside the per-frame build closure): open and
/// placement state live in signals owned by the constructor's scope.
#[derive(Clone)]
pub struct Combobox {
    edit: Rc<RefCell<TextEdit>>,
    options: Rc<Vec<String>>,
    selected: Signal<usize>,
    open: Signal<bool>,
    highlight: Signal<usize>,
    inset: Signal<(f32, f32)>,
    size: Signal<(f32, f32)>,
    anchor: Rc<Cell<Option<Element>>>,
    label: String,
    disabled: bool,
}

impl Combobox {
    /// Create a combobox pre-filled with the selected option.
    pub fn new(options: Vec<String>, selected: Signal<usize>) -> Self {
        let index = selected.get().min(options.len().saturating_sub(1));
        let initial = options.get(index).cloned().unwrap_or_default();
        Self {
            edit: Rc::new(RefCell::new(TextEdit::with_text(&initial))),
            options: Rc::new(options),
            selected,
            open: signal(false),
            highlight: signal(index),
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

    /// Enable or disable the combobox.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Current text in the field (typed or committed option).
    pub fn text(&self) -> String {
        self.edit.borrow().text().to_owned()
    }

    /// Index of the committed option.
    pub fn selected(&self) -> usize {
        self.selected.get()
    }

    /// Whether the option popup is open.
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// Close the option popup without changing the value.
    pub fn close(&self) {
        self.open.set(false);
    }

    /// Build the combobox element and, while open, its popup layer.
    pub fn view(&self) -> Element {
        use crate::popup::{POPUP_ROW_HEIGHT, popup_inset, popup_size};
        use zberg_core::{Align, Justify, portal_at};
        let len = self.options.len().max(1);
        let disabled = self.disabled;
        let name = if self.label.is_empty() {
            "Combobox".to_string()
        } else {
            self.label.clone()
        };
        let value = self.text();
        let open = self.open;
        let highlight = self.highlight;
        let selected = self.selected;
        let is_open = open.get();
        let current = self
            .selected
            .get()
            .min(self.options.len().saturating_sub(1));
        let marked = highlight.get().min(self.options.len().saturating_sub(1));
        let props = InputProps {
            label: self.label.clone(),
            placeholder: String::new(),
            disabled,
            invalid: false,
            required: false,
        };
        let edit = self.edit.clone();
        let input_state = edit.clone();
        let input = row()
            .style(
                LayoutStyle::new()
                    .height(32.0)
                    .flex_grow(1.0)
                    .align_items(Align::Center),
            )
            .class(&input_classes(&props, false))
            .role(Role::ComboBox)
            .aria_label(name.clone())
            .aria_value(value)
            .aria_expanded(is_open)
            .aria_disabled(disabled)
            .disabled(disabled)
            .on_key(move |key| {
                if disabled {
                    return false;
                }
                // Down, Up, Enter, and Escape bubble to the wrapper handler.
                handle_text_input_key(&mut input_state.borrow_mut(), key, false)
            })
            .child(text(text_input_display(&self.edit)))
            .build();
        self.anchor.set(Some(input));

        let anchor = self.anchor.clone();
        let inset = self.inset;
        let size = self.size;
        let rows = self.options.len();
        let open_popup = Rc::new(move |index: usize| {
            if let Some(element) = anchor.get() {
                let computed = popup_size(element, rows, 160.0);
                size.set(computed);
                inset.set(popup_inset(element, computed));
            }
            highlight.set(index);
            open.set(true);
        });

        let open_toggle = open_popup.clone();
        let toggle = row()
            .style(
                LayoutStyle::new()
                    .size(32.0, 32.0)
                    .align_items(Align::Center)
                    .justify(Justify::Center),
            )
            .class(&format!(
                "bg-surface-raised text-default border border-strong rounded-md {STATE_CLASSES}{}",
                dimmed(disabled)
            ))
            .role(Role::Button)
            .aria_label(format!("{name} options"))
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
                    open_toggle(selected.get().min(rows.saturating_sub(1)));
                }
            })
            .child(text("v"))
            .build();

        let bar = row()
            .style(LayoutStyle::new().height(32.0))
            .class("gap-1 w-full")
            .child(input)
            .child(toggle)
            .build();

        let open_popup_key = open_popup;
        let options_for_keys = self.options.clone();
        let edit_for_keys = self.edit.clone();
        let wrapper_key = move |key: Key| {
            if disabled {
                return false;
            }
            let is_open = open.get();
            match key {
                Key::Down if !is_open => {
                    open_popup_key(selected.get().min(len - 1));
                    true
                }
                Key::Down => {
                    highlight.update(|value| *value = (*value + 1) % len);
                    true
                }
                Key::Up if !is_open => {
                    open_popup_key(selected.get().min(len - 1));
                    true
                }
                Key::Up => {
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
                Key::Enter if is_open => {
                    let choice = highlight.get().min(len - 1);
                    if let Some(option) = options_for_keys.get(choice) {
                        selected.set(choice);
                        edit_for_keys.borrow_mut().set_text(option);
                    }
                    open.set(false);
                    true
                }
                Key::Escape if is_open => {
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
            .child(bar);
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
                let edit_click = self.edit.clone();
                let edit_keys = self.edit.clone();
                let choice_click = option.clone();
                let choice_keys = option.clone();
                let option_node = row()
                    .style(LayoutStyle::new().height(POPUP_ROW_HEIGHT))
                    .class(&format!("{fill} rounded-sm px-2"))
                    .role(Role::ListBoxOption)
                    .aria_label(option.clone())
                    .aria_selected(is_selected)
                    .on_click(move || {
                        selected.set(index);
                        highlight.set(index);
                        edit_click.borrow_mut().set_text(&choice_click);
                        open.set(false);
                    })
                    .on_key(move |key| match key {
                        Key::Enter | Key::Space => {
                            selected.set(index);
                            highlight.set(index);
                            edit_keys.borrow_mut().set_text(&choice_keys);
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
