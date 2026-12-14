use zberg_layout::{Dimension, FlexDirection};
use zberg_style::{Paint, State, Style, Theme, Token, TypeToken};

fn padding(input: &str) -> zberg_layout::EdgeInsets {
    Style::parse(input).unwrap().layout(&[]).padding.unwrap()
}

#[test]
fn padding_axes_follow_declaration_order() {
    let p = padding("p-4 px-2");
    assert_eq!((p.top, p.left, p.right), (16.0, 8.0, 8.0));
    let p = padding("px-2 p-4");
    assert_eq!((p.top, p.left), (16.0, 16.0));
}

#[test]
fn layout_classes_build_delta() {
    let layout = Style::parse("w-full max-w-md h-9 gap-2 flex-1 flex-col")
        .unwrap()
        .layout(&[]);
    assert!(matches!(layout.width, Some(Dimension::Percent(v)) if v == 100.0));
    assert!(matches!(layout.max_width, Some(Dimension::Length(v)) if v == 448.0));
    assert!(matches!(layout.height, Some(Dimension::Length(v)) if v == 36.0));
    assert_eq!(layout.gap, Some(8.0));
    assert_eq!(layout.flex_grow, Some(1.0));
    assert_eq!(layout.direction, Some(FlexDirection::Column));
}

#[test]
fn tokens_resolve_against_theme() {
    let theme = Theme::dark();
    let resolved = Style::parse("bg-surface text-muted rounded-lg")
        .unwrap()
        .resolve(&theme, &[]);
    assert_eq!(resolved.background, Some(theme.color(Token::Surface)));
    assert_eq!(resolved.text, Some(theme.color(Token::TextMuted)));
    assert_eq!(resolved.radius, 10.0);
}

#[test]
fn typography_tokens_set_size_and_line_height() {
    let resolved = Style::parse("text-sm font-semibold")
        .unwrap()
        .resolve(&Theme::light(), &[]);
    assert_eq!((resolved.font_size, resolved.line_height), (14.0, 20.0));
    assert_eq!(resolved.weight, 600);
}

#[test]
fn variants_apply_only_when_active() {
    let theme = Theme::light();
    let style = Style::parse("bg-surface hover:bg-surface-hover disabled:opacity-50").unwrap();
    assert_eq!(
        style.resolve(&theme, &[]).background,
        Some(theme.color(Token::Surface))
    );
    assert_eq!(
        style.resolve(&theme, &[State::Hover]).background,
        Some(theme.color(Token::SurfaceHover))
    );
    assert_eq!(style.resolve(&theme, &[State::Disabled]).opacity, 0.5);
}

#[test]
fn later_variant_wins() {
    let theme = Theme::light();
    let resolved = Style::parse("hover:bg-accent hover:bg-danger")
        .unwrap()
        .resolve(&theme, &[State::Hover]);
    assert_eq!(resolved.background, Some(theme.color(Token::Danger)));
}

#[test]
fn border_gets_default_color() {
    let theme = Theme::light();
    let resolved = Style::parse("border rounded-md")
        .unwrap()
        .resolve(&theme, &[]);
    assert_eq!(resolved.border, Some((1.0, theme.color(Token::Border))));
    assert_eq!(resolved.radius, 6.0);
}

#[test]
fn parse_errors_suggest_and_reject() {
    let error = Style::parse("w-ful").unwrap_err();
    assert_eq!(error.suggestion.as_deref(), Some("w-full"));
    assert!(Style::parse("hoved:bg-accent").is_err());
    assert!(Style::parse("hover:focus-visible:active:bg-accent").is_err());
}

#[test]
fn text_colors_and_sizes_are_disambiguated() {
    let theme = Theme::light();
    let size = Style::parse("text-lg text-base")
        .unwrap()
        .resolve(&theme, &[]);
    assert_eq!(size.font_size, 16.0);
    let color = Style::parse("text-danger text-success")
        .unwrap()
        .resolve(&theme, &[]);
    assert_eq!(color.text, Some(theme.color(Token::Success)));
}

#[test]
fn both_themes_meet_text_contrast() {
    for theme in [Theme::light(), Theme::dark()] {
        for token in [Token::Text, Token::TextMuted] {
            let ratio = theme
                .color(token)
                .contrast_ratio(theme.color(Token::Surface));
            assert!(ratio >= 4.5, "{token:?} contrast {ratio}");
        }
        let accent = theme
            .color(Token::AccentFg)
            .contrast_ratio(theme.color(Token::Accent));
        assert!(accent >= 4.5, "accent contrast {accent}");
    }
}

#[test]
fn opacity_and_rgba_paint() {
    assert_eq!(
        Style::parse("opacity-50")
            .unwrap()
            .resolve(&Theme::light(), &[])
            .opacity,
        0.5
    );
    let color = zberg_style::Color::rgb(1, 2, 3);
    assert_eq!(Paint::Rgba(color).resolve(&Theme::light()), color);
    assert_eq!(Theme::light().font_size(TypeToken::Sm), 14.0);
}
