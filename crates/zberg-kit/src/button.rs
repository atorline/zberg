//! Buttons.

use std::rc::Rc;

use zberg_core::{Align, Element, Justify, LayoutStyle, Role, row, text};

use crate::{ControlSize, STATE_CLASSES, Variant, centered_row, dimmed};

/// Primary action button. Click, Enter, or Space triggers `on_click` through
/// the core's `Role::Button` activation synthesis.
pub struct Button {
    label: String,
    variant: Variant,
    size: ControlSize,
    disabled: bool,
    loading: bool,
    on_click: Option<Rc<dyn Fn()>>,
}

impl Button {
    /// Create a button with the given label and default props (Primary, Md).
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: Variant::Primary,
            size: ControlSize::Md,
            disabled: false,
            loading: false,
            on_click: None,
        }
    }

    /// Set the visual variant.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Set the control size.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Enable or disable the button (disabled buttons are dimmed and not focusable).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Show a busy state and block activation.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Set the click handler. Enter and Space also activate the button through `Role::Button`.
    pub fn on_click(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Build the button element from the current props.
    pub fn view(&self) -> Element {
        let variant = match self.variant {
            Variant::Primary => {
                "bg-accent text-accent-fg border border-accent hover:bg-accent-hover active:opacity-90"
            }
            Variant::Secondary => {
                "bg-surface-raised text-default border border-strong hover:bg-surface-hover active:bg-surface-active"
            }
            Variant::Ghost => {
                "bg-surface text-default border border-surface hover:bg-surface-hover active:bg-surface-active"
            }
            Variant::Danger => {
                "bg-danger text-inverse border border-danger hover:opacity-90 active:opacity-80"
            }
        };
        let classes = format!(
            "{variant} rounded-md {} {STATE_CLASSES}{}",
            self.size.padding(),
            dimmed(self.disabled)
        );
        let on_click = self.on_click.clone();
        let enabled = !self.disabled && !self.loading;
        let display = if self.loading {
            format!("{} ...", self.label)
        } else {
            self.label.clone()
        };
        centered_row(self.size.height())
            .class(&classes)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .aria_disabled(self.disabled)
            .aria_busy(self.loading)
            .disabled(self.disabled)
            .on_click(move || {
                if enabled && let Some(handler) = &on_click {
                    handler();
                }
            })
            .child(text(display))
            .build()
    }
}

/// Square icon-only button. `label` is the accessible name; `icon` is the
/// visible glyph or short text.
pub struct IconButton {
    icon: String,
    label: String,
    variant: Variant,
    size: ControlSize,
    disabled: bool,
    on_click: Option<Rc<dyn Fn()>>,
}

impl IconButton {
    /// Create an icon button from a visible glyph and an accessible `label`.
    pub fn new(icon: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            label: label.into(),
            variant: Variant::Secondary,
            size: ControlSize::Md,
            disabled: false,
            on_click: None,
        }
    }

    /// Set the visual variant.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Set the control size.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Enable or disable the button.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set the click handler.
    pub fn on_click(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Build the icon button element.
    pub fn view(&self) -> Element {
        let fill = match self.variant {
            Variant::Primary => "bg-accent text-accent-fg border border-accent",
            Variant::Secondary => "bg-surface-raised text-default border border-strong",
            Variant::Ghost => "bg-surface text-default border border-surface",
            Variant::Danger => "bg-danger text-inverse border border-danger",
        };
        let side = self.size.height() - 4.0;
        let classes = format!("{fill} rounded-md {STATE_CLASSES}{}", dimmed(self.disabled));
        let on_click = self.on_click.clone();
        let enabled = !self.disabled;
        row()
            .style(
                LayoutStyle::new()
                    .size(side, side)
                    .align_items(Align::Center)
                    .justify(Justify::Center),
            )
            .class(&classes)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .aria_disabled(self.disabled)
            .disabled(self.disabled)
            .on_click(move || {
                if enabled && let Some(handler) = &on_click {
                    handler();
                }
            })
            .child(text(self.icon.clone()))
            .build()
    }
}
