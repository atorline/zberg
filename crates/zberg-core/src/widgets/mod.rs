//! Minimal widgets built only on core primitives: windowed list and overlay.
//! They are rebuilt by the caller after state changes; there is no region yet.

use std::cell::RefCell;
use std::rc::Rc;

use zberg_headless::{MenuState, OverlayId, OverlayStack};

use crate::events::Key;
use crate::input::TextEdit;
use crate::list::{ListStore, ScrollState, VirtualList};
use crate::reactive::{ReadSignal, Signal, signal};
use crate::tree::Element;
use crate::view::{column, portal, text};
use zberg_layout::{FlexDirection, LayoutStyle};

/// Windowed fixed-height list. `view()` builds only visible rows; the caller
/// rebuilds after scrolling or selection changes.
pub struct ListWidget<T> {
    store: ListStore<T>,
    metrics: VirtualList,
    viewport_height: f32,
    scroll: ScrollState,
    selected: Signal<Option<usize>>,
    row: Box<dyn Fn(T, bool) -> Element>,
}

impl<T: Clone + 'static> ListWidget<T> {
    pub fn new(
        row_height: f32,
        viewport_height: f32,
        key: impl Fn(&T) -> u64 + 'static,
        row: impl Fn(T, bool) -> Element + 'static,
    ) -> Self {
        Self {
            store: ListStore::new(key),
            metrics: VirtualList::new(row_height, 0),
            viewport_height,
            scroll: ScrollState::new(0.0),
            selected: signal(None),
            row: Box::new(row),
        }
    }

    pub fn set_items(&self, values: Vec<T>) {
        self.store.replace(values);
        self.clamp();
    }

    pub fn len(&self) -> usize {
        self.store.len().get()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn select(&self, index: Option<usize>) {
        self.selected.set(index);
    }

    pub fn selected(&self) -> ReadSignal<Option<usize>> {
        self.selected.read_only()
    }

    pub fn scroll_to(&self, index: usize) {
        let count = self.len();
        let offset = self.metrics.ensure_visible(
            index,
            self.scroll.offset().get(),
            self.viewport_height,
            count,
        );
        self.scroll.scroll_to(
            offset,
            self.viewport_height,
            self.metrics.total_height(count),
        );
    }

    pub fn scroll_by(&self, delta: f32) {
        let count = self.len();
        self.scroll.scroll_by(
            delta,
            self.viewport_height,
            self.metrics.total_height(count),
        );
    }

    pub fn visible_range(&self) -> std::ops::Range<usize> {
        self.metrics
            .visible_range(self.scroll.offset().get(), self.viewport_height, self.len())
    }

    pub fn view(&self) -> Element {
        let mut viewport = column().class("overflow-hidden").style(
            LayoutStyle::new()
                .direction(FlexDirection::Column)
                .height(self.viewport_height),
        );
        let selected = self.selected.get();
        let row_height = self.metrics.row_height;
        for index in self.visible_range() {
            let Some(value) = self.store.get(index) else {
                continue;
            };
            let is_selected = selected == Some(index);
            let row_element = (self.row)(value, is_selected);
            let selected_signal = self.selected;
            let wrapper = column()
                .style(LayoutStyle::new().height(row_height).flex_shrink(0.0))
                .on_click(move || selected_signal.set(Some(index)))
                .child(row_element)
                .build();
            viewport = viewport.child(wrapper);
        }
        viewport.build()
    }

    fn clamp(&self) {
        let count = self.len();
        self.scroll.scroll_to(
            self.scroll.offset().get(),
            self.viewport_height,
            self.metrics.total_height(count),
        );
    }
}

struct OverlayInner {
    id: OverlayId,
    open: Signal<bool>,
    dismissible: Signal<bool>,
    stack: RefCell<OverlayStack>,
}

/// Open/close state for one modal overlay. `view` places the overlay through a
/// portal when open; Escape order comes from `zberg-headless`.
#[derive(Clone)]
pub struct Overlay {
    inner: Rc<OverlayInner>,
}

impl Overlay {
    pub fn new(id: u64) -> Self {
        Self {
            inner: Rc::new(OverlayInner {
                id: OverlayId(id),
                open: signal(false),
                dismissible: signal(true),
                stack: RefCell::new(OverlayStack::new()),
            }),
        }
    }

    pub fn open(&self) {
        if !self.inner.open.get() {
            self.inner.open.set(true);
            self.inner
                .stack
                .borrow_mut()
                .push(self.inner.id, self.inner.dismissible.get());
        }
    }

    pub fn close(&self) {
        if self.inner.open.get() {
            self.inner.open.set(false);
            self.inner.stack.borrow_mut().close(self.inner.id);
        }
    }

    pub fn is_open(&self) -> ReadSignal<bool> {
        self.inner.open.read_only()
    }

    pub fn set_dismissible(&self, value: bool) {
        self.inner.dismissible.set(value);
    }

    /// Handle Escape. Closes only if this overlay is the dismissible top layer.
    pub fn escape(&self) -> bool {
        let closed = self.inner.stack.borrow_mut().escape();
        if closed == Some(self.inner.id) {
            self.inner.open.set(false);
            true
        } else {
            false
        }
    }

    /// Build main content plus, when open, the overlay in a portal. The overlay
    /// closure receives a handle so buttons can call `close()`.
    pub fn view(
        &self,
        main: impl FnOnce() -> Element,
        overlay: impl FnOnce(&Overlay) -> Element,
    ) -> Element {
        let main = main();
        if !self.inner.open.get() {
            return main;
        }
        let main = column().inert(true).child(main).build();
        let overlay_element = overlay(self);
        let dialog = self.clone();
        let wrapped = column()
            .on_key(move |key| match key {
                Key::Escape => dialog.escape(),
                _ => false,
            })
            .child(overlay_element)
            .build();
        column().child(main).child(portal(wrapped)).build()
    }
}

/// Single-line text input on top of `TextEdit`. `view()` renders the buffer
/// with a caret marker; the shell rebuilds after each handled key.
#[derive(Clone)]
pub struct TextInput {
    edit: Rc<RefCell<TextEdit>>,
}

impl TextInput {
    pub fn new(initial: &str) -> Self {
        Self {
            edit: Rc::new(RefCell::new(TextEdit::with_text(initial))),
        }
    }

    pub fn text(&self) -> String {
        self.edit.borrow().text().to_owned()
    }

    pub fn set_text(&self, value: &str) {
        *self.edit.borrow_mut() = TextEdit::with_text(value);
    }

    pub fn view(&self) -> Element {
        input_view(&self.edit, 32.0, false)
    }
}

/// Multi-line variant of [`TextInput`]; Enter inserts a newline.
#[derive(Clone)]
pub struct TextArea {
    edit: Rc<RefCell<TextEdit>>,
}

impl TextArea {
    pub fn new(initial: &str) -> Self {
        Self {
            edit: Rc::new(RefCell::new(TextEdit::with_text(initial))),
        }
    }

    pub fn text(&self) -> String {
        self.edit.borrow().text().to_owned()
    }

    pub fn view(&self) -> Element {
        input_view(&self.edit, 96.0, true)
    }
}

fn input_view(edit: &Rc<RefCell<TextEdit>>, height: f32, multiline: bool) -> Element {
    let state = edit.clone();
    let display = text_input_display(edit);
    let value = edit.borrow().text().to_owned();
    let role = if multiline {
        crate::a11y::Role::MultilineTextInput
    } else {
        crate::a11y::Role::TextInput
    };
    column()
        .style(LayoutStyle::new().height(height))
        .class("bg-surface-raised border border-strong rounded-md px-2")
        .role(role)
        .aria_value(value)
        .on_key(move |key| handle_text_input_key(&mut state.borrow_mut(), key, multiline))
        .child(text(display))
        .build()
}

/// Render an edit buffer with a trailing bar cursor for plain widgets.
pub fn text_input_display(edit: &Rc<RefCell<TextEdit>>) -> String {
    let edit = edit.borrow();
    let value = edit.text();
    let cursor = edit.cursor().min(value.len());
    format!("{}|{}", &value[..cursor], &value[cursor..])
}

/// Shared key mapping for single- and multi-line text inputs.
pub fn handle_text_input_key(edit: &mut TextEdit, key: Key, multiline: bool) -> bool {
    match key {
        Key::Char(character) => {
            edit.insert(&character.to_string());
            true
        }
        Key::Space => {
            edit.insert(" ");
            true
        }
        Key::Enter if multiline => {
            edit.insert("\n");
            true
        }
        Key::Backspace => {
            edit.delete_backward();
            true
        }
        Key::Delete => {
            edit.delete_forward();
            true
        }
        Key::Left => {
            edit.move_left(false);
            true
        }
        Key::Right => {
            edit.move_right(false);
            true
        }
        Key::SelectLeft => {
            edit.move_left(true);
            true
        }
        Key::SelectRight => {
            edit.move_right(true);
            true
        }
        Key::SelectHome => {
            edit.move_home(true);
            true
        }
        Key::SelectEnd => {
            edit.move_end(true);
            true
        }
        Key::Home => {
            edit.move_home(false);
            true
        }
        Key::End => {
            edit.move_end(false);
            true
        }
        _ => false,
    }
}

/// Keyboard and click driven menu backed by `MenuState`. `view()` renders rows
/// and an `on_key` handler for Up/Down/Enter/Escape.
#[derive(Clone)]
pub struct MenuWidget {
    state: Rc<RefCell<MenuState>>,
    items: Vec<String>,
}

impl MenuWidget {
    pub fn new(items: Vec<String>) -> Self {
        let count = items.len();
        Self {
            state: Rc::new(RefCell::new(MenuState::new(count))),
            items,
        }
    }

    pub fn open(&self) {
        self.state.borrow_mut().open();
    }

    pub fn is_open(&self) -> bool {
        self.state.borrow().is_open()
    }

    pub fn active(&self) -> Option<usize> {
        self.state.borrow().active()
    }

    pub fn view(&self, on_select: impl Fn(usize) + 'static) -> Element {
        let on_select: Rc<dyn Fn(usize)> = Rc::new(on_select);
        let key_state = self.state.clone();
        let enter_select = on_select.clone();
        let mut root = column()
            .class("bg-surface-raised border border-strong rounded-md p-1 gap-1")
            .on_key(move |key| match key {
                Key::Down => {
                    key_state.borrow_mut().next();
                    true
                }
                Key::Up => {
                    key_state.borrow_mut().prev();
                    true
                }
                Key::Enter => {
                    let selected = key_state.borrow_mut().select();
                    if let Some(index) = selected {
                        enter_select(index);
                    }
                    selected.is_some()
                }
                Key::Escape => {
                    key_state.borrow_mut().close();
                    true
                }
                _ => false,
            });
        let active = self.active();
        for (index, label) in self.items.iter().enumerate() {
            let class = if Some(index) == active {
                "bg-accent text-inverse rounded-sm px-2"
            } else {
                "bg-surface-raised text-default px-2"
            };
            let state = self.state.clone();
            let callback = on_select.clone();
            let row = column()
                .style(LayoutStyle::new().height(28.0))
                .class(class)
                .on_click(move || {
                    if let Some(selected) = state.borrow_mut().activate(index) {
                        callback(selected);
                    }
                })
                .child(text(label.clone()))
                .build();
            root = root.child(row);
        }
        root.build()
    }
}
