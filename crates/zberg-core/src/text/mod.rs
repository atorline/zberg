//! Text styles and measurement. Measurement needs the `text` feature; the style
//! type is always available so the tree can store it.

/// Typographic properties for one text node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    pub size: f32,
    pub line_height: f32,
    pub weight: u16,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            size: 14.0,
            line_height: 20.0,
            weight: 400,
        }
    }
}

impl TextStyle {
    pub fn new(size: f32, line_height: f32) -> Self {
        Self {
            size,
            line_height,
            weight: 400,
        }
    }

    pub fn weight(mut self, weight: u16) -> Self {
        self.weight = weight;
        self
    }
}

#[cfg(feature = "text")]
mod engine;

#[cfg(feature = "text")]
pub use engine::TextEngine;
