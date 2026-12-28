//! Feedback and identity: banner, badge, avatar, toast.

use zberg_core::{Align, Element, Justify, LayoutStyle, Role, column, row, text};

use crate::{ControlSize, Tone, centered_row};

/// Inline status banner. Danger and warning tones use the `Alert` role;
/// info and success use `Status`.
pub struct Banner {
    tone: Tone,
    message: String,
    title: Option<String>,
}

impl Banner {
    /// Create a banner with a semantic tone and message.
    pub fn new(tone: Tone, message: impl Into<String>) -> Self {
        Self {
            tone,
            message: message.into(),
            title: None,
        }
    }

    /// Add an optional bold title line above the message.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Build the banner element.
    pub fn view(&self) -> Element {
        let mut banner = column()
            .class("bg-surface-raised border border-strong rounded-md px-3 py-2 gap-1 w-full");
        if let Some(title) = &self.title {
            banner = banner.child(
                column()
                    .class("text-default font-semibold")
                    .child(text(title.clone()))
                    .build(),
            );
        }
        banner = banner.child(
            column()
                .class(self.tone.text_class())
                .child(text(self.message.clone()))
                .build(),
        );
        banner
            .role(self.tone.role())
            .aria_label(self.message.clone())
            .build()
    }
}

/// Small status label.
pub struct Badge {
    label: String,
    tone: Tone,
}

impl Badge {
    /// Create a badge with the given label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            tone: Tone::Info,
        }
    }

    /// Set the semantic tone.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Build the badge element.
    pub fn view(&self) -> Element {
        let fill = match self.tone {
            Tone::Info => "bg-surface-active",
            Tone::Success | Tone::Warning | Tone::Danger => {
                "bg-surface-raised border border-strong"
            }
        };
        centered_row(20.0)
            .class(&format!(
                "{fill} {} rounded-full px-2 text-sm",
                self.tone.text_class()
            ))
            .role(Role::Label)
            .aria_label(self.label.clone())
            .child(text(self.label.clone()))
            .build()
    }
}

/// Initials avatar. `label` is the accessible name (full name); defaults to
/// the initials when not set.
pub struct Avatar {
    initials: String,
    label: Option<String>,
    size: ControlSize,
}

impl Avatar {
    /// Create an avatar showing initials.
    pub fn new(initials: impl Into<String>) -> Self {
        Self {
            initials: initials.into(),
            label: None,
            size: ControlSize::Md,
        }
    }

    /// Set the accessible name (defaults to the initials).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Set the avatar size.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Build the avatar element.
    pub fn view(&self) -> Element {
        let side = match self.size {
            ControlSize::Sm => 24.0,
            ControlSize::Md => 32.0,
            ControlSize::Lg => 40.0,
        };
        let name = self.label.clone().unwrap_or_else(|| self.initials.clone());
        row()
            .style(
                LayoutStyle::new()
                    .size(side, side)
                    .align_items(Align::Center)
                    .justify(Justify::Center),
            )
            .class("bg-accent text-accent-fg rounded-full")
            .role(Role::Image)
            .aria_label(name)
            .child(text(self.initials.clone()))
            .build()
    }
}

/// Floating status message. Danger and warning tones use `Alert`; info and
/// success use `Status`. These roles are live regions; the platform
/// announcement bridge arrives with accesskit in M7b.
pub struct Toast {
    tone: Tone,
    message: String,
}

impl Toast {
    /// Create a status toast with a tone and message.
    pub fn new(tone: Tone, message: impl Into<String>) -> Self {
        Self {
            tone,
            message: message.into(),
        }
    }

    /// Build the toast element.
    pub fn view(&self) -> Element {
        centered_row(36.0)
            .class("bg-surface-raised border border-strong rounded-lg px-4 gap-2")
            .role(self.tone.role())
            .aria_label(self.message.clone())
            .child(
                column()
                    .class(self.tone.text_class())
                    .child(text(self.message.clone()))
                    .build(),
            )
            .build()
    }
}
