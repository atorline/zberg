//! Zberg — a native Rust UI toolkit by Atorline.
//!
//! This is the facade crate: it re-exports, never wraps. Every type here is the
//! same type as in the crate that owns it, so a component written against
//! `zberg_core` accepts values that came through `zberg`.
//!
//! ```
//! use zberg::prelude::*;
//!
//! let clicks = signal(0);
//! let view = column()
//!     .class("bg-surface p-4 gap-2")
//!     .child(text(format!("Clicked {} times", clicks.get())))
//!     .child(
//!         Button::new("Click me")
//!             .on_click(move || clicks.update(|value| *value += 1))
//!             .view(),
//!     )
//!     .build();
//! # let _ = view;
//! ```
//!
//! # Features
//!
//! - `desktop` (default): window shell, [`run`], [`run_with`], [`RunOptions`].
//! - `style` (default): re-export of `zberg-style` as [`style`].
//! - `headless` (default through `kit`): re-export of `zberg-headless` as [`headless`].
//! - `kit` (default): re-export of `zberg-kit` as [`kit`].
//!
//! See `plan/M6.md` for the feature matrix CI verifies.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub use zberg_core as core;
pub use zberg_core::*;

#[cfg(feature = "headless")]
pub use zberg_headless as headless;
#[cfg(feature = "kit")]
pub use zberg_kit as kit;
#[cfg(feature = "desktop")]
pub use zberg_shell as shell;
#[cfg(feature = "style")]
pub use zberg_style as style;

/// Common imports for applications.
pub mod prelude {
    pub use zberg_core::prelude::*;

    #[cfg(feature = "kit")]
    pub use zberg_kit::prelude::*;
    #[cfg(feature = "style")]
    pub use zberg_style::prelude::*;
}

#[cfg(feature = "desktop")]
pub use app::{RunOptions, run, run_with};

#[cfg(feature = "desktop")]
mod app {
    use zberg_core::Element;
    use zberg_shell::{ShellOptions, Theme};

    /// Options for [`run_with`]. Build with [`RunOptions::new`] and the
    /// chainable setters.
    #[derive(Clone, Debug)]
    pub struct RunOptions {
        /// Window title.
        pub title: String,
        /// Initial window width in logical pixels.
        pub width: u32,
        /// Initial window height in logical pixels.
        pub height: u32,
        /// Theme used to resolve style tokens.
        pub theme: Theme,
    }

    impl RunOptions {
        /// Default options: 800x600 window titled "Zberg" with the light theme.
        pub fn new() -> Self {
            Self::default()
        }

        /// Set the window title.
        pub fn title(mut self, title: impl Into<String>) -> Self {
            self.title = title.into();
            self
        }

        /// Set the initial window size in logical pixels.
        pub fn size(mut self, width: u32, height: u32) -> Self {
            self.width = width;
            self.height = height;
            self
        }

        /// Set the theme (light, dark, or high contrast).
        pub fn theme(mut self, theme: Theme) -> Self {
            self.theme = theme;
            self
        }

        fn into_shell(self) -> ShellOptions {
            ShellOptions {
                title: self.title,
                width: self.width,
                height: self.height,
                theme: self.theme,
            }
        }
    }

    impl Default for RunOptions {
        fn default() -> Self {
            Self {
                title: "Zberg".into(),
                width: 800,
                height: 600,
                theme: Theme::light(),
            }
        }
    }

    /// Open a window with default options and rebuild `root` on every dirty
    /// frame. This is a one-line forwarder to `zberg_shell::run`.
    pub fn run(root: impl Fn() -> Element + 'static) -> Result<(), Box<dyn std::error::Error>> {
        zberg_shell::run(root, RunOptions::default().into_shell())
    }

    /// Open a window with explicit [`RunOptions`].
    pub fn run_with(
        root: impl Fn() -> Element + 'static,
        options: RunOptions,
    ) -> Result<(), Box<dyn std::error::Error>> {
        zberg_shell::run(root, options.into_shell())
    }
}
