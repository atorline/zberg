//! cosmic-text measurement. No rasterization: this is metrics only.

use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping};

use zberg_layout::{AvailableSpace, KnownSize, Size};

use super::TextStyle;

/// Holds the font database. Construct once and reuse; creating it scans system
/// fonts and is not cheap.
pub struct TextEngine {
    fonts: FontSystem,
}

impl TextEngine {
    pub fn new() -> Self {
        Self {
            fonts: FontSystem::new(),
        }
    }

    pub fn measure(
        &mut self,
        text: &str,
        style: TextStyle,
        known: KnownSize,
        available: Size<AvailableSpace>,
    ) -> Size<f32> {
        let width_limit = known
            .width
            .or(known.parent_width)
            .or(match available.width {
                AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });

        let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(style.size, style.line_height));
        let attrs = Attrs::new()
            .family(Family::SansSerif)
            .weight(cosmic_text::fontdb::Weight(style.weight));
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
        buffer.set_size(width_limit, None);
        buffer.shape_until_scroll(&mut self.fonts, false);

        let mut width = 0.0f32;
        let mut height = style.line_height;
        for run in buffer.layout_runs() {
            width = width.max(run.line_w);
            height = height.max(run.line_y + run.line_height);
        }

        Size::new(width.ceil(), height.ceil())
    }
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}
