//! Per-node render states: hover, active, focus-visible, and automatic disabled.

use tiny_skia::Pixmap;
use zberg_core::{Element, LayoutStyle, Size, column, compute_layout, row};
use zberg_render::{RenderOptions, Renderer};
use zberg_style::{Color, State, Theme, Token};

fn layout(root: Element) -> Element {
    let mut engine = zberg_render::text_engine();
    compute_layout(root, Size::new(200.0, 100.0), &mut engine).expect("layout");
    root
}

fn pixel(pixmap: &Pixmap, x: u32, y: u32) -> [u8; 3] {
    let index = ((y * pixmap.width() + x) * 4) as usize;
    let data = pixmap.data();
    [data[index], data[index + 1], data[index + 2]]
}

fn rgb(color: Color) -> [u8; 3] {
    // Color is premultiplied; scene colors are opaque.
    [color.r, color.g, color.b]
}

fn styled_button() -> Element {
    column()
        .style(LayoutStyle::new().size(120.0, 40.0))
        .class(
            "bg-surface text-default border border-strong focus-visible:border-focus-ring \
             hover:bg-accent active:bg-surface-active disabled:bg-accent disabled:opacity-50",
        )
        .build()
}

#[test]
fn per_node_states_paint_only_their_own_element() {
    let theme = Theme::light();
    let mut renderer = Renderer::new();
    let root = layout(
        row()
            .style(LayoutStyle::new().size(200.0, 100.0))
            .child(styled_button())
            .child(styled_button())
            .build(),
    );
    let children = zberg_core::children(root);
    let (first, second) = (children[0], children[1]);
    let rect_first = zberg_core::node_layout(first).expect("first rect");
    let rect_second = zberg_core::node_layout(second).expect("second rect");
    let bg_first = ((rect_first.x + 60.0) as u32, (rect_first.y + 20.0) as u32);
    let bg_second = ((rect_second.x + 60.0) as u32, (rect_second.y + 20.0) as u32);
    let border_first = ((rect_first.x + 60.0) as u32, rect_first.y as u32);
    let border_second = ((rect_second.x + 60.0) as u32, rect_second.y as u32);

    let options = RenderOptions::new(200, 100);
    let base = renderer.render(root, &theme, &options);
    assert_eq!(
        pixel(&base, bg_first.0, bg_first.1),
        rgb(theme.color(Token::Surface))
    );
    let base_border = pixel(&base, border_first.0, border_first.1);
    assert_eq!(base_border, pixel(&base, border_second.0, border_second.1));

    // Focus-visible on the first only. The border is antialiased, so compare
    // hue (the focus ring is indigo while the base border is neutral gray).
    let options = RenderOptions::new(200, 100).node_states([(first, State::FocusVisible)]);
    let focused = renderer.render(root, &theme, &options);
    let focus_border = pixel(&focused, border_first.0, border_first.1);
    assert_ne!(
        focus_border, base_border,
        "focused node gets the focus ring"
    );
    assert!(
        focus_border[2] as i32 - focus_border[0] as i32 > 40,
        "focus ring is indigo: {focus_border:?}"
    );
    assert_eq!(
        pixel(&focused, border_second.0, border_second.1),
        base_border,
        "sibling keeps its normal border"
    );

    // Hover on the second only.
    let options = RenderOptions::new(200, 100).node_states([(second, State::Hover)]);
    let hovered = renderer.render(root, &theme, &options);
    assert_eq!(
        pixel(&hovered, bg_second.0, bg_second.1),
        rgb(theme.color(Token::Accent)),
        "hovered node paints its hover background"
    );
    assert_eq!(
        pixel(&hovered, bg_first.0, bg_first.1),
        rgb(theme.color(Token::Surface)),
        "sibling is untouched"
    );

    // Active on the first only.
    let options = RenderOptions::new(200, 100).node_states([(first, State::Active)]);
    let active = renderer.render(root, &theme, &options);
    assert_eq!(
        pixel(&active, bg_first.0, bg_first.1),
        rgb(theme.color(Token::SurfaceActive))
    );
    assert_eq!(
        pixel(&active, bg_second.0, bg_second.1),
        rgb(theme.color(Token::Surface))
    );
}

#[test]
fn disabled_nodes_get_the_disabled_state_automatically() {
    let theme = Theme::light();
    let mut renderer = Renderer::new();
    let button = column()
        .style(LayoutStyle::new().size(120.0, 40.0))
        .class("bg-accent border border-accent disabled:opacity-50")
        .disabled(true)
        .build();
    let root = layout(
        column()
            .style(LayoutStyle::new().size(200.0, 100.0))
            .child(button)
            .build(),
    );
    // Opaque black backdrop isolates the blended result.
    let options = RenderOptions::new(200, 100).background(Color::rgb(0, 0, 0));
    let rendered = renderer.render(root, &theme, &options);
    let rect = zberg_core::node_layout(button).expect("button rect");
    let center = pixel(&rendered, (rect.x + 60.0) as u32, (rect.y + 20.0) as u32);
    let accent = rgb(theme.color(Token::Accent));
    for channel in 0..3 {
        let expected = accent[channel] as f32 * 0.5;
        let delta = (center[channel] as f32 - expected).abs();
        assert!(
            delta <= 3.0,
            "channel {channel}: got {}, expected about {expected} (accent {accent:?})",
            center[channel]
        );
    }
}
