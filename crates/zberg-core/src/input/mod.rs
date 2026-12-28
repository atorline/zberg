//! Headless input model: grapheme-safe text editing, selection, undo/redo, and
//! focus order. OS clipboard, IME, and cursor rendering arrive with the shell in M7.

use unicode_segmentation::UnicodeSegmentation;

/// Snapshot used by undo. Offsets are byte offsets at grapheme boundaries.
#[derive(Clone)]
struct Snapshot {
    text: String,
    anchor: usize,
    focus: usize,
}

/// Single- or multi-line text buffer with selection and undo history.
///
/// Offsets are bytes. Every public operation keeps them on char boundaries;
/// callers can treat them as opaque positions and use them for rendering.
pub struct TextEdit {
    text: String,
    anchor: usize,
    focus: usize,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    history_limit: usize,
}

impl TextEdit {
    pub fn new() -> Self {
        Self::with_text("")
    }

    /// Replace the buffer and place the cursor at the end; clears undo history.
    pub fn set_text(&mut self, text: impl Into<String>) {
        *self = Self::with_text(text);
    }

    pub fn with_text(text: impl Into<String>) -> Self {
        let text = text.into();
        let end = text.len();
        Self {
            text,
            anchor: end,
            focus: end,
            undo: Vec::new(),
            redo: Vec::new(),
            history_limit: 100,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.focus
    }

    /// Normalized selection, or `None` when the cursor is collapsed.
    pub fn selection(&self) -> Option<(usize, usize)> {
        if self.anchor == self.focus {
            None
        } else {
            Some((self.anchor.min(self.focus), self.anchor.max(self.focus)))
        }
    }

    pub fn selected_text(&self) -> Option<&str> {
        let (start, end) = self.selection()?;
        self.text.get(start..end)
    }

    pub fn set_cursor(&mut self, offset: usize) {
        let offset = self.clamp_boundary(offset);
        self.anchor = offset;
        self.focus = offset;
    }

    pub fn select(&mut self, anchor: usize, focus: usize) {
        self.anchor = self.clamp_boundary(anchor);
        self.focus = self.clamp_boundary(focus);
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.focus = self.text.len();
    }

    /// Insert text, replacing the selection. The cursor lands after the insert.
    pub fn insert(&mut self, value: &str) {
        if value.is_empty() {
            return;
        }
        self.record();
        let (start, end) = self.selection().unwrap_or((self.focus, self.focus));
        self.text.replace_range(start..end, value);
        let cursor = start + value.len();
        self.anchor = cursor;
        self.focus = cursor;
    }

    pub fn delete_backward(&mut self) -> bool {
        if let Some((start, end)) = self.selection() {
            self.record();
            self.text.replace_range(start..end, "");
            self.anchor = start;
            self.focus = start;
            return true;
        }
        if self.focus == 0 {
            return false;
        }
        let start = prev_grapheme(&self.text, self.focus);
        self.record();
        self.text.replace_range(start..self.focus, "");
        self.anchor = start;
        self.focus = start;
        true
    }

    pub fn delete_forward(&mut self) -> bool {
        if let Some((start, end)) = self.selection() {
            self.record();
            self.text.replace_range(start..end, "");
            self.anchor = start;
            self.focus = start;
            return true;
        }
        if self.focus >= self.text.len() {
            return false;
        }
        let end = next_grapheme(&self.text, self.focus);
        self.record();
        self.text.replace_range(self.focus..end, "");
        self.anchor = self.focus;
        true
    }

    /// Cut the selection and return it. The caller writes it to the OS clipboard.
    pub fn cut(&mut self) -> Option<String> {
        let (start, end) = self.selection()?;
        self.record();
        let removed = self.text[start..end].to_owned();
        self.text.replace_range(start..end, "");
        self.anchor = start;
        self.focus = start;
        Some(removed)
    }

    pub fn move_left(&mut self, extend: bool) {
        let next = if self.selection().is_some() && !extend {
            self.selection().unwrap().0
        } else {
            prev_grapheme(&self.text, self.focus)
        };
        self.move_to(next, extend);
    }

    pub fn move_right(&mut self, extend: bool) {
        let next = if self.selection().is_some() && !extend {
            self.selection().unwrap().1
        } else {
            next_grapheme(&self.text, self.focus)
        };
        self.move_to(next, extend);
    }

    pub fn move_home(&mut self, extend: bool) {
        let start = self.text[..self.focus]
            .rfind('\n')
            .map(|index| index + 1)
            .unwrap_or(0);
        self.move_to(start, extend);
    }

    pub fn move_end(&mut self, extend: bool) {
        let end = self.text[self.focus..]
            .find('\n')
            .map(|index| self.focus + index)
            .unwrap_or(self.text.len());
        self.move_to(end, extend);
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo.push(self.snapshot());
        self.restore(previous);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(self.snapshot());
        self.restore(next);
        true
    }

    fn move_to(&mut self, offset: usize, extend: bool) {
        let offset = self.clamp_boundary(offset);
        if !extend {
            self.anchor = offset;
        }
        self.focus = offset;
    }

    fn record(&mut self) {
        self.undo.push(self.snapshot());
        if self.undo.len() > self.history_limit {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.text.clone(),
            anchor: self.anchor,
            focus: self.focus,
        }
    }

    fn restore(&mut self, snapshot: Snapshot) {
        self.text = snapshot.text;
        self.anchor = snapshot.anchor;
        self.focus = snapshot.focus;
    }

    fn clamp_boundary(&self, offset: usize) -> usize {
        let offset = offset.min(self.text.len());
        if self.text.is_char_boundary(offset) {
            offset
        } else {
            prev_char_boundary(&self.text, offset)
        }
    }
}

impl Default for TextEdit {
    fn default() -> Self {
        Self::new()
    }
}

fn prev_grapheme(text: &str, offset: usize) -> usize {
    text[..offset]
        .grapheme_indices(true)
        .next_back()
        .map(|(index, _)| index)
        .unwrap_or(0)
}

fn next_grapheme(text: &str, offset: usize) -> usize {
    text[offset..]
        .grapheme_indices(true)
        .next()
        .map(|(index, grapheme)| offset + index + grapheme.len())
        .unwrap_or(text.len())
}

fn prev_char_boundary(text: &str, offset: usize) -> usize {
    let mut index = offset;
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

/// Opaque focus target, created by the widget layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FocusKey(u64);

impl FocusKey {
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    pub const fn id(self) -> u64 {
        self.0
    }
}

/// Tab order and current focus. No window, no events: the shell wires this to keys.
#[derive(Default)]
pub struct FocusManager {
    order: Vec<FocusKey>,
    focused: Option<FocusKey>,
}

impl FocusManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, key: FocusKey) {
        if !self.order.contains(&key) {
            self.order.push(key);
        }
    }

    pub fn remove(&mut self, key: FocusKey) {
        let was_focused = self.focused == Some(key);
        let index = self.order.iter().position(|item| *item == key);
        self.order.retain(|item| *item != key);
        if was_focused {
            self.focused = if self.order.is_empty() {
                None
            } else {
                let fallback = index.unwrap_or(0).min(self.order.len() - 1);
                Some(self.order[fallback])
            };
        }
    }

    pub fn focused(&self) -> Option<FocusKey> {
        self.focused
    }

    pub fn focus(&mut self, key: FocusKey) -> bool {
        if self.order.contains(&key) {
            self.focused = Some(key);
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.focused = None;
    }

    pub fn focus_next(&mut self) -> Option<FocusKey> {
        self.cycle(1)
    }

    pub fn focus_prev(&mut self) -> Option<FocusKey> {
        self.cycle(-1)
    }

    fn cycle(&mut self, step: isize) -> Option<FocusKey> {
        if self.order.is_empty() {
            return None;
        }
        let current = self
            .focused
            .and_then(|key| self.order.iter().position(|item| *item == key));
        let index = match current {
            Some(index) => {
                let len = self.order.len() as isize;
                (((index as isize + step) % len) + len) % len
            }
            None => {
                if step > 0 {
                    0
                } else {
                    self.order.len() as isize - 1
                }
            }
        };
        let key = self.order[index as usize];
        self.focused = Some(key);
        Some(key)
    }
}
