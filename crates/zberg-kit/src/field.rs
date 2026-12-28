//! Form field wrapper.

use zberg_core::{Element, Role, column, text};

/// Wraps a label, a control, optional hint, and optional error text.
///
/// The field renders the label and messages; the control carries its own
/// `required()` / `invalid()` state so assistive tech reads it on the control.
pub struct Field {
    label: String,
    control: Element,
    hint: Option<String>,
    error: Option<String>,
    required: bool,
}

impl Field {
    /// Wrap `control` with a visible label and optional hint or error text.
    pub fn new(label: impl Into<String>, control: Element) -> Self {
        Self {
            label: label.into(),
            control,
            hint: None,
            error: None,
            required: false,
        }
    }

    /// Set helper text shown below the control.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Set error text shown below the control; marks the field invalid.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Mark the field as required (adds `*` to the label).
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Build the field element.
    pub fn view(&self) -> Element {
        let label_text = if self.required {
            format!("{} *", self.label)
        } else {
            self.label.clone()
        };
        let mut field = column()
            .class("gap-1 w-full")
            .role(Role::Group)
            .aria_label(self.label.clone())
            .aria_required(self.required)
            .aria_invalid(self.error.is_some())
            .child(
                column()
                    .class("text-default font-medium")
                    .child(text(label_text))
                    .build(),
            )
            .child(self.control);
        if let Some(hint) = &self.hint {
            field = field.child(
                column()
                    .class("text-muted text-sm")
                    .role(Role::Label)
                    .aria_label(hint.clone())
                    .child(text(hint.clone()))
                    .build(),
            );
        }
        if let Some(error) = &self.error {
            field = field.child(
                column()
                    .class("text-danger text-sm")
                    .role(Role::Label)
                    .aria_label(error.clone())
                    .child(text(error.clone()))
                    .build(),
            );
        }
        field.build()
    }
}
