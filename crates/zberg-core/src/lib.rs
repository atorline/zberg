//! Zberg core: arena handles, fine-grained signals, scopes, and a retained node tree.
//!
//! The public surface is intentionally small. Rendering, layout, styling, and
//! widgets live in other crates; this crate must stay headless and dependency-free.
//!
//! # Mental model
//!
//! - `signal` stores a value in an arena owned by the current [`Scope`].
//! - [`memo`] derives a value lazily and stops propagation when `PartialEq` says equal.
//! - Element builders create nodes in a retained tree; nothing is re-run on change.
//! - All handles are `Copy`, `!Send`, and become invalid when their scope is disposed.
//!
//! # Modules
//!
//! - [`reactive`]: signals, memos, effects, batching.
//! - [`scope`]: ownership and disposal.
//! - [`tree`]: retained node storage and traversal.
//! - [`view`]: builders used by `view!`.
//! - [`diagnostics`]: live arena counts for tests and devtools.

#![forbid(unsafe_code)]

mod arena;

pub mod a11y;
#[cfg(feature = "accesskit")]
pub mod accesskit;

pub mod diagnostics;
pub mod events;
pub mod input;
#[cfg(feature = "text")]
pub mod layout;
pub mod list;
pub mod reactive;
pub mod scope;
pub mod text;
pub mod tree;
pub mod view;
pub mod widgets;

pub use a11y::{
    A11yAttrs, A11yNode, LiveAnnouncement, Politeness, Role, a11y_tree, live_announcements,
    subtree_text,
};
pub use diagnostics::take_dirty;
pub use events::{Key, activate, dispatch_click, dispatch_key, focusables, hit_test};
pub use input::{FocusKey, FocusManager, TextEdit};
#[cfg(feature = "text")]
pub use layout::{compute_layout, viewport};
pub use list::{ListStore, ScrollState, VirtualList};
pub use reactive::{Effect, Memo, ReadSignal, Signal, batch, effect, memo, signal, untrack};
pub use scope::{Scope, create_scope, current_scope, dispose_scope, with_scope};
#[cfg(feature = "text")]
pub use text::TextEngine;
pub use text::TextStyle;
#[cfg(feature = "text")]
pub use tree::node_text_style;
pub use tree::parent_of_public as parent;
pub use tree::{
    Element, NodeKind, a11y_attrs, absolute_rect, children, is_disabled, is_inert, node_count,
    node_kind, node_layout, node_style, node_text, role_of,
};
pub use view::{
    Container, TextSource, column, portal, portal_at, row, spacer, stack, text, text_with_style,
};
pub use widgets::{
    ListWidget, MenuWidget, Overlay, TextArea, TextInput, handle_text_input_key, text_input_display,
};
pub use zberg_layout::{
    Align, AlignContent, Dimension, Display, EdgeInsets, FlexDirection, FlexWrap, Justify,
    LayoutError, LayoutRect, LayoutStyle, Position, Size,
};

pub mod prelude {
    pub use crate::{
        Align, Dimension, Effect, Element, Justify, Key, LayoutStyle, Memo, Overlay, ReadSignal,
        Role, Scope, Signal, Size, TextEdit, a11y_tree, batch, children, column, compute_layout,
        create_scope, dispatch_click, dispatch_key, effect, focusables, hit_test, memo, portal,
        row, signal, spacer, stack, text, with_scope,
    };
}

#[cfg(feature = "macros")]
pub use zberg_macros::view;
