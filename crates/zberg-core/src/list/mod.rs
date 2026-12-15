//! Headless list support: keyed store with per-item signals, virtualization
//! math, and scroll state. Rendering and events arrive with the shell.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

use crate::reactive::{ReadSignal, Signal, signal};

struct Item<T> {
    key: u64,
    value: Signal<T>,
}

struct Inner<T> {
    items: Vec<Item<T>>,
    index: HashMap<u64, usize>,
}

/// Keyed list with one signal per item. `replace` diffs by key and reuses
/// signals, so unchanged rows keep their subscriptions.
pub struct ListStore<T> {
    key: Box<dyn Fn(&T) -> u64>,
    inner: RefCell<Inner<T>>,
    len: Signal<usize>,
    version: Signal<u64>,
}

impl<T: Clone + 'static> ListStore<T> {
    pub fn new(key: impl Fn(&T) -> u64 + 'static) -> Self {
        Self {
            key: Box::new(key),
            inner: RefCell::new(Inner {
                items: Vec::new(),
                index: HashMap::new(),
            }),
            len: signal(0usize),
            version: signal(0u64),
        }
    }

    pub fn len(&self) -> ReadSignal<usize> {
        self.len.read_only()
    }

    pub fn is_empty(&self) -> bool {
        self.len.get() == 0
    }

    /// Bumped on structural changes (push, remove, replace).
    pub fn version(&self) -> ReadSignal<u64> {
        self.version.read_only()
    }

    pub fn get(&self, index: usize) -> Option<T> {
        let inner = self.inner.borrow();
        inner.items.get(index).map(|item| item.value.get())
    }

    /// Reactive handle to one item. Removed items keep a stale signal; callers
    /// should stop reading after a structural change.
    pub fn item(&self, index: usize) -> Option<ReadSignal<T>> {
        let inner = self.inner.borrow();
        inner.items.get(index).map(|item| item.value.read_only())
    }

    pub fn key_of(&self, index: usize) -> Option<u64> {
        self.inner.borrow().items.get(index).map(|item| item.key)
    }

    pub fn key_index(&self, key: u64) -> Option<usize> {
        self.inner.borrow().index.get(&key).copied()
    }

    pub fn set(&self, index: usize, value: T) {
        let inner = self.inner.borrow();
        if let Some(item) = inner.items.get(index) {
            item.value.set(value);
        }
    }

    pub fn push(&self, value: T) -> usize {
        let key = (self.key)(&value);
        let mut inner = self.inner.borrow_mut();
        let position = inner.items.len();
        inner.items.push(Item {
            key,
            value: signal(value),
        });
        inner.index.insert(key, position);
        drop(inner);
        self.bump();
        position
    }

    pub fn remove(&self, index: usize) -> Option<T> {
        let mut inner = self.inner.borrow_mut();
        if index >= inner.items.len() {
            return None;
        }
        let item = inner.items.remove(index);
        let value = item.value.get();
        inner.index.remove(&item.key);
        let shifted: Vec<u64> = inner.items[index..].iter().map(|item| item.key).collect();
        for (offset, key) in shifted.into_iter().enumerate() {
            inner.index.insert(key, index + offset);
        }
        drop(inner);
        self.bump();
        Some(value)
    }

    /// Replace contents by key. Existing keys are updated in place; new keys
    /// get fresh signals; missing keys are dropped.
    pub fn replace(&self, values: Vec<T>) {
        let old = {
            let mut inner = self.inner.borrow_mut();
            std::mem::take(&mut inner.items)
        };
        let mut existing: HashMap<u64, Signal<T>> =
            old.into_iter().map(|item| (item.key, item.value)).collect();

        let mut items = Vec::with_capacity(values.len());
        let mut index = HashMap::with_capacity(values.len());
        for value in values {
            let key = (self.key)(&value);
            let signal = match existing.remove(&key) {
                Some(signal) => {
                    signal.set(value);
                    signal
                }
                None => signal(value),
            };
            index.insert(key, items.len());
            items.push(Item { key, value: signal });
        }

        *self.inner.borrow_mut() = Inner { items, index };
        self.bump();
    }

    fn bump(&self) {
        self.len.set(self.inner.borrow().items.len());
        self.version.update(|value| *value = value.wrapping_add(1));
    }
}

/// Fixed-height virtualization math.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VirtualList {
    pub row_height: f32,
    pub overscan: usize,
}

impl VirtualList {
    pub fn new(row_height: f32, overscan: usize) -> Self {
        Self {
            row_height,
            overscan,
        }
    }

    pub fn visible_range(&self, offset: f32, viewport_height: f32, count: usize) -> Range<usize> {
        if count == 0 || self.row_height <= 0.0 || viewport_height <= 0.0 {
            return 0..0;
        }
        let offset = offset.max(0.0);
        let first = (offset / self.row_height).floor() as usize;
        let visible = (viewport_height / self.row_height).ceil() as usize;
        let start = first.saturating_sub(self.overscan).min(count);
        let end = (first + visible + self.overscan).min(count);
        start..end.max(start)
    }

    pub fn total_height(&self, count: usize) -> f32 {
        count as f32 * self.row_height
    }

    pub fn offset_for_index(&self, index: usize) -> f32 {
        index as f32 * self.row_height
    }

    /// Scroll offset that brings `index` fully into view, or keeps the current
    /// offset if it is already visible.
    pub fn ensure_visible(
        &self,
        index: usize,
        offset: f32,
        viewport_height: f32,
        count: usize,
    ) -> f32 {
        let max = (self.total_height(count) - viewport_height).max(0.0);
        let top = self.offset_for_index(index);
        let bottom = top + self.row_height;
        if top < offset {
            top.clamp(0.0, max)
        } else if bottom > offset + viewport_height {
            (bottom - viewport_height).clamp(0.0, max)
        } else {
            offset.clamp(0.0, max)
        }
    }
}

/// Reactive scroll offset with clamping.
pub struct ScrollState {
    offset: Signal<f32>,
}

impl ScrollState {
    pub fn new(initial: f32) -> Self {
        Self {
            offset: signal(initial.max(0.0)),
        }
    }

    pub fn offset(&self) -> ReadSignal<f32> {
        self.offset.read_only()
    }

    pub fn scroll_to(&self, value: f32, viewport_height: f32, content_height: f32) {
        let max = (content_height - viewport_height).max(0.0);
        self.offset.set(value.clamp(0.0, max));
    }

    pub fn scroll_by(&self, delta: f32, viewport_height: f32, content_height: f32) {
        let current = self.offset.get();
        self.scroll_to(current + delta, viewport_height, content_height);
    }
}
