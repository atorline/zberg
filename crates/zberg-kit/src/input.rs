//! Text entry: single-line input, multi-line area, and editable combobox.

use std::cell::RefCell;
use std::rc::Rc;

use zberg_core::{
    Element, Key, LayoutStyle, Role, Signal, TextEdit, column, handle_text_input_key, row, text,
    text_input_display,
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
    pub fn new(initial: &str) -> Self {
        Self {
            edit: Rc::new(RefCell::new(TextEdit::with_text(initial))),
            props: InputProps::default(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.props.label = label.into();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.props.placeholder = placeholder.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.props.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.props.invalid = invalid;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.props.required = required;
        self
    }

    pub fn text(&self) -> String {
        self.edit.borrow().text().to_owned()
    }

    pub fn set_text(&self, value: &str) {
        *self.edit.borrow_mut() = TextEdit::with_text(value);
    }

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
    pub fn new(initial: &str) -> Self {
        Self {
            edit: Rc::new(RefCell::new(TextEdit::with_text(initial))),
            props: InputProps::default(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.props.label = label.into();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.props.placeholder = placeholder.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.props.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.props.invalid = invalid;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.props.required = required;
        self
    }

    pub fn text(&self) -> String {
        self.edit.borrow().text().to_owned()
    }

    pub fn set_text(&self, value: &str) {
        *self.edit.borrow_mut() = TextEdit::with_text(value);
    }

    pub fn view(&self) -> Element {
        input_view(&self.edit, &self.props, true)
    }
}

/// Editable combobox: type freely, or step through options with Up/Down or
/// the toggle button. Up/Down replace the text with the neighbouring option.
#[derive(Clone)]
pub struct Combobox {
    edit: Rc<RefCell<TextEdit>>,
    options: Rc<Vec<String>>,
    selected: Signal<usize>,
    label: String,
    disabled: bool,
}

impl Combobox {
    pub fn new(options: Vec<String>, selected: Signal<usize>) -> Self {
        let index = selected.get().min(options.len().saturating_sub(1));
        let initial = options.get(index).cloned().unwrap_or_default();
        Self {
            edit: Rc::new(RefCell::new(TextEdit::with_text(&initial))),
            options: Rc::new(options),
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

    pub fn text(&self) -> String {
        self.edit.borrow().text().to_owned()
    }

    pub fn selected(&self) -> usize {
        self.selected.get()
    }

    pub fn view(&self) -> Element {
        use zberg_core::Align;
        let name = if self.label.is_empty() {
            "Combobox".to_string()
        } else {
            self.label.clone()
        };
        let value = self.text();
        let props = InputProps {
            label: self.label.clone(),
            placeholder: String::new(),
            disabled: self.disabled,
            invalid: false,
            required: false,
        };
        let disabled = self.disabled;
        let edit = self.edit.clone();
        let options = self.options.clone();
        let selected = self.selected;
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
            .aria_disabled(disabled)
            .aria_expanded(false)
            .disabled(disabled)
            .on_key(move |key| {
                if disabled {
                    return false;
                }
                match key {
                    Key::Down => {
                        let len = options.len();
                        if len == 0 {
                            return true;
                        }
                        let next = (selected.get().min(len - 1) + 1) % len;
                        selected.set(next);
                        edit.borrow_mut().set_text(&options[next]);
                        true
                    }
                    Key::Up => {
                        let len = options.len();
                        if len == 0 {
                            return true;
                        }
                        let next = (selected.get().min(len - 1) + len - 1) % len;
                        selected.set(next);
                        edit.borrow_mut().set_text(&options[next]);
                        true
                    }
                    other => handle_text_input_key(&mut edit.borrow_mut(), other, false),
                }
            })
            .child(text(text_input_display(&self.edit)))
            .build();

        let options = self.options.clone();
        let selected = self.selected;
        let edit = self.edit.clone();
        let toggle = row()
            .style(
                LayoutStyle::new()
                    .size(32.0, 32.0)
                    .align_items(Align::Center)
                    .justify(zberg_core::Justify::Center),
            )
            .class(&format!(
                "bg-surface-raised text-default border border-strong rounded-md {STATE_CLASSES}{}",
                dimmed(disabled)
            ))
            .role(Role::Button)
            .aria_label(format!("{name} options"))
            .aria_disabled(disabled)
            .disabled(disabled)
            .on_click(move || {
                if disabled || options.is_empty() {
                    return;
                }
                let next = (selected.get().min(options.len() - 1) + 1) % options.len();
                selected.set(next);
                edit.borrow_mut().set_text(&options[next]);
            })
            .child(text("v"))
            .build();

        row()
            .style(LayoutStyle::new().height(32.0))
            .class("gap-1 w-full")
            .child(input)
            .child(toggle)
            .build()
    }
}
