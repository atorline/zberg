//! CPU dev renderer. It draws the retained tree with tiny-skia and shapes text
//! with cosmic-text. Not a production renderer: no damage tracking, no GPU, no
//! glyph atlas eviction.
//!
//! Fonts are pinned to the bundled Inter file so golden images are stable across
//! machines.

use std::sync::Arc;

use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, SwashCache, SwashContent};
use tiny_skia::{
    BlendMode, Color as SkColor, FillRule, Paint, PathBuilder, Pixmap, PixmapPaint, Rect as SkRect,
    Stroke, Transform,
};
use zberg_core::{
    Element, NodeKind, TextEngine, TextStyle, absolute_rect, children, is_disabled, node_kind,
    node_layout, node_style, node_text, node_text_style,
};
use zberg_style::{Color, State, Theme};

pub struct RenderOptions {
    pub width: u32,
    pub height: u32,
    pub scale: f32,
    pub background: Option<Color>,
    /// States applied to every node (used by golden tests to render a whole
    /// scene in one state).
    pub states: Vec<State>,
    /// States applied to individual nodes (used by the shell for hover, press,
    /// and keyboard focus). Combined with `states` and with `Disabled`, which
    /// is derived automatically from the node tree.
    pub node_states: Vec<(Element, State)>,
}

impl RenderOptions {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            scale: 1.0,
            background: None,
            states: Vec::new(),
            node_states: Vec::new(),
        }
    }

    /// Add per-node states for this frame.
    pub fn node_states(mut self, states: impl IntoIterator<Item = (Element, State)>) -> Self {
        self.node_states.extend(states);
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    pub fn states(mut self, states: &[State]) -> Self {
        self.states = states.to_vec();
        self
    }
}

pub struct Renderer {
    fonts: FontSystem,
    cache: SwashCache,
}

struct StateResolver<'a> {
    global: &'a [State],
    per_node: &'a [(Element, State)],
}

impl StateResolver<'_> {
    fn states_for(&self, element: Element) -> Vec<State> {
        let mut states = self.global.to_vec();
        for (node, state) in self.per_node {
            if *node == element && !states.contains(state) {
                states.push(*state);
            }
        }
        if is_disabled(element) && !states.contains(&State::Disabled) {
            states.push(State::Disabled);
        }
        states
    }
}

const INTER: &[u8] = include_bytes!("../assets/Inter.ttf");

/// Measurement engine pinned to the same embedded Inter font the renderer
/// rasterizes. Use this with `compute_layout` so widths match drawn text.
pub fn text_engine() -> TextEngine {
    TextEngine::with_font(INTER, "Inter")
}

impl Renderer {
    pub fn new() -> Self {
        let font = cosmic_text::fontdb::Source::Binary(Arc::new(INTER.to_vec()));
        Self {
            fonts: FontSystem::new_with_fonts([font]),
            cache: SwashCache::new(),
        }
    }

    pub fn render(&mut self, root: Element, theme: &Theme, options: &RenderOptions) -> Pixmap {
        let resolver = StateResolver {
            global: &options.states,
            per_node: &options.node_states,
        };
        let scale = options.scale.max(0.1);
        let width = (options.width as f32 * scale).ceil() as u32;
        let height = (options.height as f32 * scale).ceil() as u32;
        let mut pixmap = Pixmap::new(width.max(1), height.max(1)).expect("render target");
        let background = options
            .background
            .unwrap_or_else(|| theme.color(zberg_style::Token::Surface));
        pixmap.fill(to_skia(background, 1.0));

        self.render_element(&mut pixmap, root, 0.0, 0.0, theme, &resolver, None, scale);
        let mut portals = Vec::new();
        collect_portals(root, &mut portals);
        for portal in portals {
            // Portal content is painted in root coordinates; the portal's own
            // absolute origin (its parent's position) offsets the layer.
            let origin = absolute_rect(portal).unwrap_or(zberg_core::LayoutRect {
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
            });
            for child in children(portal) {
                self.render_element(
                    &mut pixmap,
                    child,
                    origin.x,
                    origin.y,
                    theme,
                    &resolver,
                    None,
                    scale,
                );
            }
        }
        pixmap
    }

    #[allow(clippy::too_many_arguments)]
    fn render_element(
        &mut self,
        pixmap: &mut Pixmap,
        element: Element,
        offset_x: f32,
        offset_y: f32,
        theme: &Theme,
        resolver: &StateResolver<'_>,
        inherited_text: Option<Color>,
        scale: f32,
    ) {
        if node_kind(element) == Some(NodeKind::Portal) {
            return;
        }
        let Some(rect) = node_layout(element) else {
            return;
        };
        let x = offset_x + rect.x;
        let y = offset_y + rect.y;

        let active = resolver.states_for(element);
        let resolved = node_style(element).map(|style| style.resolve(theme, &active));
        let opacity = resolved.map(|style| style.opacity).unwrap_or(1.0);
        let radius = resolved.map(|style| style.radius).unwrap_or(0.0);

        if let Some(style) = resolved {
            let border = style.border;
            draw_rect(
                pixmap,
                x,
                y,
                rect.width,
                rect.height,
                radius,
                style.background,
                border,
                opacity,
                scale,
            );
        }

        let text_color = resolved
            .and_then(|style| style.text)
            .or(inherited_text)
            .unwrap_or_else(|| theme.color(zberg_style::Token::Text));

        if let Some(text) = node_text(element)
            && node_kind(element) == Some(NodeKind::Text)
        {
            let style = node_text_style(element);
            self.draw_text(
                pixmap,
                &text,
                style,
                x,
                y,
                rect.width.max(1.0),
                text_color,
                opacity,
                scale,
            );
        }

        let clip = resolved.map(|style| style.clip).unwrap_or(false);
        if clip && rect.width > 0.0 && rect.height > 0.0 {
            let cw = (rect.width * scale).ceil().max(1.0) as u32;
            let ch = (rect.height * scale).ceil().max(1.0) as u32;
            if let Some(mut layer) = Pixmap::new(cw, ch) {
                for child in children(element) {
                    self.render_element(
                        &mut layer,
                        child,
                        -x,
                        -y,
                        theme,
                        resolver,
                        Some(text_color),
                        scale,
                    );
                }
                pixmap.draw_pixmap(
                    (x * scale).round() as i32,
                    (y * scale).round() as i32,
                    layer.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
                return;
            }
        }
        for child in children(element) {
            self.render_element(
                pixmap,
                child,
                x,
                y,
                theme,
                resolver,
                Some(text_color),
                scale,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text(
        &mut self,
        pixmap: &mut Pixmap,
        text: &str,
        style: TextStyle,
        x: f32,
        y: f32,
        width: f32,
        color: Color,
        opacity: f32,
        scale: f32,
    ) {
        if text.is_empty() {
            return;
        }
        let font_size = style.size * scale;
        let line_height = style.line_height * scale;
        let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(font_size, line_height));
        let attrs = Attrs::new()
            .family(Family::Name("Inter"))
            .weight(cosmic_text::fontdb::Weight(style.weight));
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
        buffer.set_size(Some(width * scale), None);
        buffer.shape_until_scroll(&mut self.fonts, false);

        let base_x = x * scale;
        let base_y = y * scale;
        for run in buffer.layout_runs() {
            for glyph in run.glyphs.iter() {
                let physical = glyph.physical((0.0, 0.0), 1.0);
                let Some(image) = self.cache.get_image(&mut self.fonts, physical.cache_key) else {
                    continue;
                };
                let gx = base_x as i32 + physical.x + image.placement.left;
                let gy = base_y as i32 + run.line_y as i32 + physical.y - image.placement.top;
                blit_glyph(pixmap, gx, gy, image, color, opacity);
            }
        }
    }
}

fn collect_portals(element: Element, out: &mut Vec<Element>) {
    if node_kind(element) == Some(NodeKind::Portal) {
        out.push(element);
        return;
    }
    for child in children(element) {
        collect_portals(child, out);
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_rect(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    radius: f32,
    fill: Option<Color>,
    border: Option<(f32, Color)>,
    opacity: f32,
    scale: f32,
) {
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let x = x * scale;
    let y = y * scale;
    let width = width * scale;
    let height = height * scale;
    let radius = radius * scale;
    let Some(rect) = SkRect::from_xywh(x, y, width, height) else {
        return;
    };
    let Some(path) = rounded_path(rect, radius) else {
        return;
    };

    if let Some(color) = fill {
        let paint = Paint {
            anti_alias: true,
            blend_mode: BlendMode::SourceOver,
            shader: tiny_skia::Shader::SolidColor(to_skia(color, opacity)),
            ..Default::default()
        };
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    if let Some((width, color)) = border {
        let paint = Paint {
            anti_alias: true,
            shader: tiny_skia::Shader::SolidColor(to_skia(color, opacity)),
            ..Default::default()
        };
        let stroke = Stroke {
            width: width * scale,
            ..Default::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn rounded_path(rect: SkRect, radius: f32) -> Option<tiny_skia::Path> {
    let r = radius
        .min(rect.width() * 0.5)
        .min(rect.height() * 0.5)
        .max(0.0);
    if r <= 0.01 {
        return Some(PathBuilder::from_rect(rect));
    }
    let (x, y, w, h) = (rect.x(), rect.y(), rect.width(), rect.height());
    let k = 0.552_284_8 * r;
    let mut builder = PathBuilder::new();
    builder.move_to(x + r, y);
    builder.line_to(x + w - r, y);
    builder.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    builder.line_to(x + w, y + h - r);
    builder.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    builder.line_to(x + r, y + h);
    builder.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    builder.line_to(x, y + r);
    builder.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    builder.close();
    builder.finish()
}

fn blit_glyph(
    pixmap: &mut Pixmap,
    x0: i32,
    y0: i32,
    image: &cosmic_text::SwashImage,
    color: Color,
    opacity: f32,
) {
    let w = image.placement.width as i32;
    let h = image.placement.height as i32;
    if w <= 0 || h <= 0 {
        return;
    }
    let pw = pixmap.width() as i32;
    let ph = pixmap.height() as i32;
    let stride = pw * 4;
    let data = pixmap.data_mut();
    let alpha_scale = (opacity.clamp(0.0, 1.0) * 255.0) as u32;
    let (cr, cg, cb, ca) = (
        color.r as u32,
        color.g as u32,
        color.b as u32,
        color.a as u32,
    );

    for row in 0..h {
        let py = y0 + row;
        if py < 0 || py >= ph {
            continue;
        }
        for col in 0..w {
            let px = x0 + col;
            if px < 0 || px >= pw {
                continue;
            }
            let index = (row * w + col) as usize;
            if image.content != SwashContent::Mask {
                continue;
            }
            let a = image.data[index] as u32 * ca / 255 * alpha_scale / 255;
            if a == 0 {
                continue;
            }
            let di = (py * stride + px * 4) as usize;
            let inv = 255 - a;
            data[di] = ((cr * a / 255) + data[di] as u32 * inv / 255) as u8;
            data[di + 1] = ((cg * a / 255) + data[di + 1] as u32 * inv / 255) as u8;
            data[di + 2] = ((cb * a / 255) + data[di + 2] as u32 * inv / 255) as u8;
            data[di + 3] = (a + data[di + 3] as u32 * inv / 255) as u8;
        }
    }
}

fn to_skia(color: Color, opacity: f32) -> SkColor {
    let alpha = (color.a as f32 / 255.0 * opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
    SkColor::from_rgba8(color.r, color.g, color.b, alpha)
}
