//! Component kit built only on Zberg's public API.
//!
//! # Conventions
//!
//! - Every component is a plain builder struct. Props are plain values or
//!   [`Signal`](zberg_core::Signal) handles; the view is rebuilt per dirty frame
//!   by the caller (see `Harness::frame` and the shell loop), so a rebuild reads
//!   the current value.
//! - Two-way state (checked, selected, on) is a `Signal` owned by the
//!   application. One-way state (disabled, invalid, loading, labels, options)
//!   is passed as values.
//! - Every interactive component sets an accessibility role, name, and state
//!   through the public `role` / `aria_*` builders, and blocks pointer and
//!   keyboard activation when disabled through `Container::disabled`.
//! - Styling uses only utility classes parsed by `zberg-style`.
//! - No component touches internal APIs. If the kit needs something, it is
//!   added to `zberg-core`'s public surface first.
//!
//! # Example
//!
//! ```
//! use zberg_core::{column, signal};
//! use zberg_kit::{Button, Checkbox};
//!
//! let agree = signal(false);
//! let view = column()
//!     .child(Checkbox::new("I agree", agree).view())
//!     .child(Button::new("Continue").on_click(move || agree.set(true)).view())
//!     .build();
//! # let _ = view;
//! ```

#![deny(missing_docs)]

mod button;
mod feedback;
mod field;
mod input;
mod popup;
mod selection;

use zberg_core::LayoutStyle;

pub use button::{Button, IconButton};
pub use feedback::{Avatar, Badge, Banner, Toast};
pub use field::Field;
pub use input::{Combobox, TextArea, TextInput};
pub use selection::{Checkbox, Radio, Select, Switch, Tabs};

/// Visual weight of a control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// High-emphasis action on an accent background.
    Primary,
    /// Medium-emphasis action on a raised surface.
    Secondary,
    /// Low-emphasis action without a visible border.
    Ghost,
    /// Destructive action on a danger background.
    Danger,
}

/// Control height and padding. Named `ControlSize` so it does not collide with
/// `zberg_core::Size` (layout dimensions) in glob preludes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlSize {
    /// Compact controls (28 px).
    Sm,
    /// Default controls (36 px).
    Md,
    /// Large controls (44 px).
    Lg,
}

impl ControlSize {
    /// Height in logical pixels for this control size.
    pub fn height(self) -> f32 {
        match self {
            ControlSize::Sm => 28.0,
            ControlSize::Md => 36.0,
            ControlSize::Lg => 44.0,
        }
    }

    fn padding(self) -> &'static str {
        match self {
            ControlSize::Sm => "px-2 text-sm",
            ControlSize::Md => "px-3",
            ControlSize::Lg => "px-4 text-lg",
        }
    }
}

/// Semantic intent for banners, badges, and toasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Neutral informational message.
    Info,
    /// Positive confirmation.
    Success,
    /// Needs attention but is not an error.
    Warning,
    /// Error or destructive outcome.
    Danger,
}

impl Tone {
    pub(crate) fn text_class(self) -> &'static str {
        match self {
            Tone::Info => "text-default",
            Tone::Success => "text-success",
            Tone::Warning => "text-warning",
            Tone::Danger => "text-danger",
        }
    }

    /// Danger and warning tones are announced assertively as `Alert`.
    pub(crate) fn role(self) -> zberg_core::Role {
        match self {
            Tone::Info | Tone::Success => zberg_core::Role::Status,
            Tone::Warning | Tone::Danger => zberg_core::Role::Alert,
        }
    }
}

/// Shared class suffix for focus-visible rings. Disabled dimming is applied as
/// a base `opacity-50` class by each component until per-node state resolution
/// lands in M7b.
pub(crate) const STATE_CLASSES: &str = "focus-visible:border-focus-ring";

/// Base class that dims a disabled control without state resolution.
pub(crate) fn dimmed(disabled: bool) -> &'static str {
    if disabled { " opacity-50" } else { "" }
}

/// Single-line row with vertically centered content.
pub(crate) fn centered_row(height: f32) -> zberg_core::Container {
    use zberg_core::Align;
    zberg_core::row().style(LayoutStyle::new().height(height).align_items(Align::Center))
}

/// Shared component prelude.
pub mod prelude {
    pub use crate::{
        Avatar, Badge, Banner, Button, Checkbox, Combobox, ControlSize, Field, IconButton, Radio,
        Select, Switch, Tabs, TextArea, TextInput, Toast, Tone, Variant,
    };
}
