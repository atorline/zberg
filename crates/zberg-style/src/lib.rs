//! Class-to-style engine for Zberg. Parses utility classes into typed style
//! layers, resolves theme tokens, and reports contrast.
//!
//! This crate is standalone: it produces layout deltas and resolved visual
//! values. Rendering arrives in a later milestone.

use std::fmt;

use zberg_layout::{Dimension, EdgeInsets, FlexDirection};

/// 8-bit RGBA color. Alpha is only used for non-text fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// WCAG 2.1 contrast ratio. Alpha is ignored; both colors are treated as opaque.
    pub fn contrast_ratio(self, other: Self) -> f32 {
        let a = self.relative_luminance();
        let b = other.relative_luminance();
        let (light, dark) = if a > b { (a, b) } else { (b, a) };
        (light + 0.05) / (dark + 0.05)
    }

    fn relative_luminance(self) -> f32 {
        fn channel(value: u8) -> f32 {
            let v = value as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }
}

/// Semantic color token. Raw palette values are deliberately absent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Token {
    Surface,
    SurfaceRaised,
    SurfaceSunken,
    SurfaceHover,
    SurfaceActive,
    Text,
    TextMuted,
    TextSubtle,
    TextInverse,
    Border,
    BorderStrong,
    Accent,
    AccentHover,
    AccentFg,
    Danger,
    Success,
    Warning,
    FocusRing,
    Selection,
}

impl Token {
    pub const ALL: [Token; 19] = [
        Token::Surface,
        Token::SurfaceRaised,
        Token::SurfaceSunken,
        Token::SurfaceHover,
        Token::SurfaceActive,
        Token::Text,
        Token::TextMuted,
        Token::TextSubtle,
        Token::TextInverse,
        Token::Border,
        Token::BorderStrong,
        Token::Accent,
        Token::AccentHover,
        Token::AccentFg,
        Token::Danger,
        Token::Success,
        Token::Warning,
        Token::FocusRing,
        Token::Selection,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    Token(Token),
    Rgba(Color),
}

impl Paint {
    pub fn resolve(self, theme: &Theme) -> Color {
        match self {
            Paint::Token(token) => theme.color(token),
            Paint::Rgba(color) => color,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeToken {
    Xs,
    Sm,
    Base,
    Lg,
    Xl,
    Xl2,
}

impl TypeToken {
    const fn index(self) -> usize {
        match self {
            TypeToken::Xs => 0,
            TypeToken::Sm => 1,
            TypeToken::Base => 2,
            TypeToken::Lg => 3,
            TypeToken::Xl => 4,
            TypeToken::Xl2 => 5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadiusToken {
    Sm,
    Md,
    Lg,
    Xl,
    Full,
}

impl RadiusToken {
    const fn index(self) -> usize {
        match self {
            RadiusToken::Sm => 0,
            RadiusToken::Md => 1,
            RadiusToken::Lg => 2,
            RadiusToken::Xl => 3,
            RadiusToken::Full => 4,
        }
    }
}

/// Theme: semantic colors plus typography and radius scales.
#[derive(Clone, Debug)]
pub struct Theme {
    colors: [Color; 19],
    type_sizes: [f32; 6],
    type_lines: [f32; 6],
    radii: [f32; 5],
}

impl Theme {
    pub fn light() -> Self {
        let mut theme = Self::base();
        theme.set(Token::Surface, Color::rgb(255, 255, 255));
        theme.set(Token::SurfaceRaised, Color::rgb(247, 248, 250));
        theme.set(Token::SurfaceSunken, Color::rgb(238, 240, 244));
        theme.set(Token::SurfaceHover, Color::rgb(240, 242, 246));
        theme.set(Token::SurfaceActive, Color::rgb(230, 233, 240));
        theme.set(Token::Text, Color::rgb(17, 19, 24));
        theme.set(Token::TextMuted, Color::rgb(75, 85, 99));
        theme.set(Token::TextSubtle, Color::rgb(107, 114, 128));
        theme.set(Token::TextInverse, Color::rgb(255, 255, 255));
        theme.set(Token::Border, Color::rgb(226, 230, 238));
        theme.set(Token::BorderStrong, Color::rgb(203, 210, 222));
        theme.set(Token::Accent, Color::rgb(79, 70, 229));
        theme.set(Token::AccentHover, Color::rgb(67, 56, 202));
        theme.set(Token::AccentFg, Color::rgb(255, 255, 255));
        theme.set(Token::Danger, Color::rgb(220, 38, 38));
        theme.set(Token::Success, Color::rgb(22, 163, 74));
        theme.set(Token::Warning, Color::rgb(217, 119, 6));
        theme.set(Token::FocusRing, Color::rgb(79, 70, 229));
        theme.set(Token::Selection, Color::rgba(79, 70, 229, 26));
        theme
    }

    /// High-contrast theme: black canvas, white text, yellow accent, cyan focus ring.
    pub fn high_contrast() -> Self {
        let mut theme = Self::base();
        theme.set(Token::Surface, Color::rgb(0, 0, 0));
        theme.set(Token::SurfaceRaised, Color::rgb(10, 10, 10));
        theme.set(Token::SurfaceSunken, Color::rgb(0, 0, 0));
        theme.set(Token::SurfaceHover, Color::rgb(26, 26, 26));
        theme.set(Token::SurfaceActive, Color::rgb(38, 38, 38));
        theme.set(Token::Text, Color::rgb(255, 255, 255));
        theme.set(Token::TextMuted, Color::rgb(224, 224, 224));
        theme.set(Token::TextSubtle, Color::rgb(192, 192, 192));
        theme.set(Token::TextInverse, Color::rgb(0, 0, 0));
        theme.set(Token::Border, Color::rgb(255, 255, 255));
        theme.set(Token::BorderStrong, Color::rgb(255, 255, 255));
        theme.set(Token::Accent, Color::rgb(255, 212, 0));
        theme.set(Token::AccentHover, Color::rgb(255, 225, 77));
        theme.set(Token::AccentFg, Color::rgb(0, 0, 0));
        theme.set(Token::Danger, Color::rgb(255, 107, 107));
        theme.set(Token::Success, Color::rgb(74, 222, 128));
        theme.set(Token::Warning, Color::rgb(250, 204, 21));
        theme.set(Token::FocusRing, Color::rgb(0, 229, 255));
        theme.set(Token::Selection, Color::rgba(0, 229, 255, 40));
        theme
    }

    pub fn dark() -> Self {
        let mut theme = Self::base();
        theme.set(Token::Surface, Color::rgb(18, 22, 28));
        theme.set(Token::SurfaceRaised, Color::rgb(24, 29, 37));
        theme.set(Token::SurfaceSunken, Color::rgb(14, 17, 22));
        theme.set(Token::SurfaceHover, Color::rgb(27, 32, 40));
        theme.set(Token::SurfaceActive, Color::rgb(34, 40, 51));
        theme.set(Token::Text, Color::rgb(230, 233, 239));
        theme.set(Token::TextMuted, Color::rgb(154, 164, 178));
        theme.set(Token::TextSubtle, Color::rgb(125, 134, 149));
        theme.set(Token::TextInverse, Color::rgb(11, 13, 16));
        theme.set(Token::Border, Color::rgb(31, 37, 48));
        theme.set(Token::BorderStrong, Color::rgb(42, 50, 64));
        theme.set(Token::Accent, Color::rgb(99, 90, 255));
        theme.set(Token::AccentHover, Color::rgb(124, 92, 255));
        theme.set(Token::AccentFg, Color::rgb(255, 255, 255));
        theme.set(Token::Danger, Color::rgb(239, 68, 68));
        theme.set(Token::Success, Color::rgb(34, 197, 94));
        theme.set(Token::Warning, Color::rgb(245, 158, 11));
        theme.set(Token::FocusRing, Color::rgb(129, 140, 248));
        theme.set(Token::Selection, Color::rgba(99, 90, 255, 40));
        theme
    }

    fn base() -> Self {
        Self {
            colors: [Color::rgb(0, 0, 0); 19],
            type_sizes: [12.0, 14.0, 16.0, 20.0, 24.0, 30.0],
            type_lines: [16.0, 20.0, 24.0, 28.0, 32.0, 36.0],
            radii: [4.0, 6.0, 10.0, 14.0, 999.0],
        }
    }

    fn set(&mut self, token: Token, color: Color) {
        self.colors[token.index()] = color;
    }

    pub fn color(&self, token: Token) -> Color {
        self.colors[token.index()]
    }

    pub fn font_size(&self, token: TypeToken) -> f32 {
        self.type_sizes[token.index()]
    }

    pub fn line_height(&self, token: TypeToken) -> f32 {
        self.type_lines[token.index()]
    }

    pub fn radius(&self, token: RadiusToken) -> f32 {
        self.radii[token.index()]
    }

    pub fn with_accent(mut self, accent: Color) -> Self {
        self.set(Token::Accent, accent);
        self.set(Token::FocusRing, accent);
        self
    }
}

/// Interaction state used by variant prefixes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum State {
    Hover,
    Active,
    FocusVisible,
    Disabled,
    Selected,
}

impl State {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "hover" => Some(State::Hover),
            "active" => Some(State::Active),
            "focus-visible" => Some(State::FocusVisible),
            "disabled" => Some(State::Disabled),
            "selected" => Some(State::Selected),
            _ => None,
        }
    }
}

/// Layout properties contributed by classes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutDelta {
    pub padding: Option<EdgeInsets>,
    pub gap: Option<f32>,
    pub width: Option<Dimension>,
    pub height: Option<Dimension>,
    pub max_width: Option<Dimension>,
    pub flex_grow: Option<f32>,
    pub direction: Option<FlexDirection>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Layer {
    padding: Option<EdgeInsets>,
    gap: Option<f32>,
    width: Option<Dimension>,
    height: Option<Dimension>,
    max_width: Option<Dimension>,
    flex_grow: Option<f32>,
    direction: Option<FlexDirection>,
    background: Option<Paint>,
    text: Option<Paint>,
    border_color: Option<Paint>,
    border_width: Option<f32>,
    radius: Option<RadiusToken>,
    font_size: Option<TypeToken>,
    line_height: Option<f32>,
    weight: Option<u16>,
    opacity: Option<f32>,
    clip: bool,
}

impl Layer {
    fn merge(&mut self, other: Layer) {
        if let Some(value) = other.padding {
            self.padding = Some(value);
        }
        if let Some(value) = other.gap {
            self.gap = Some(value);
        }
        if let Some(value) = other.width {
            self.width = Some(value);
        }
        if let Some(value) = other.height {
            self.height = Some(value);
        }
        if let Some(value) = other.max_width {
            self.max_width = Some(value);
        }
        if let Some(value) = other.flex_grow {
            self.flex_grow = Some(value);
        }
        if let Some(value) = other.direction {
            self.direction = Some(value);
        }
        if let Some(value) = other.background {
            self.background = Some(value);
        }
        if let Some(value) = other.text {
            self.text = Some(value);
        }
        if let Some(value) = other.border_color {
            self.border_color = Some(value);
        }
        if let Some(value) = other.border_width {
            self.border_width = Some(value);
        }
        if let Some(value) = other.radius {
            self.radius = Some(value);
        }
        if let Some(value) = other.font_size {
            self.font_size = Some(value);
        }
        if let Some(value) = other.line_height {
            self.line_height = Some(value);
        }
        if let Some(value) = other.weight {
            self.weight = Some(value);
        }
        if let Some(value) = other.opacity {
            self.opacity = Some(value);
        }
        if other.clip {
            self.clip = true;
        }
    }

    fn layout(&self) -> LayoutDelta {
        LayoutDelta {
            padding: self.padding,
            gap: self.gap,
            width: self.width,
            height: self.height,
            max_width: self.max_width,
            flex_grow: self.flex_grow,
            direction: self.direction,
        }
    }
}

/// Parsed class string: base layer plus ordered state variants.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Style {
    base: Layer,
    variants: Vec<(Vec<State>, Layer)>,
}

/// Visual properties after theme resolution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedStyle {
    pub background: Option<Color>,
    pub text: Option<Color>,
    pub border: Option<(f32, Color)>,
    pub radius: f32,
    pub font_size: f32,
    pub line_height: f32,
    pub weight: u16,
    pub opacity: f32,
    pub clip: bool,
}

impl Default for ResolvedStyle {
    fn default() -> Self {
        Self {
            background: None,
            text: None,
            border: None,
            radius: 0.0,
            font_size: 14.0,
            line_height: 20.0,
            weight: 400,
            opacity: 1.0,
            clip: false,
        }
    }
}

impl Style {
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        let mut style = Style::default();
        for token in input.split_whitespace() {
            let mut parts: Vec<&str> = token.split(':').collect();
            let class = parts.pop().unwrap_or(token);
            if parts.len() > 2 {
                return Err(ParseError::new(
                    token,
                    "at most two variant prefixes are supported",
                ));
            }
            let mut states = Vec::with_capacity(parts.len());
            for prefix in parts {
                let Some(state) = State::parse(prefix) else {
                    return Err(ParseError::new(
                        token,
                        format!("unknown variant `{prefix}`"),
                    ));
                };
                states.push(state);
            }

            let target = if states.is_empty() {
                &mut style.base
            } else if let Some(index) = style
                .variants
                .iter()
                .position(|(existing, _)| *existing == states)
            {
                &mut style.variants[index].1
            } else {
                style.variants.push((states, Layer::default()));
                &mut style.variants.last_mut().expect("just pushed").1
            };
            parse_class(class, target).map_err(|mut error| {
                error.full = token.to_owned();
                error
            })?;
        }
        Ok(style)
    }

    /// Merge base and every variant whose states are all active, in declaration order.
    fn merged(&self, states: &[State]) -> Layer {
        let mut layer = self.base.clone();
        for (variant_states, variant) in &self.variants {
            if variant_states.iter().all(|state| states.contains(state)) {
                layer.merge(variant.clone());
            }
        }
        layer
    }

    pub fn layout(&self, states: &[State]) -> LayoutDelta {
        self.merged(states).layout()
    }

    pub fn resolve(&self, theme: &Theme, states: &[State]) -> ResolvedStyle {
        let layer = self.merged(states);
        let font_size = layer
            .font_size
            .map(|token| theme.font_size(token))
            .unwrap_or(14.0);
        let line_height = layer
            .line_height
            .or_else(|| layer.font_size.map(|token| theme.line_height(token)))
            .unwrap_or(20.0);
        let border = layer.border_width.map(|width| {
            let color = layer
                .border_color
                .map(|paint| paint.resolve(theme))
                .unwrap_or_else(|| theme.color(Token::Border));
            (width, color)
        });
        ResolvedStyle {
            background: layer.background.map(|paint| paint.resolve(theme)),
            text: layer.text.map(|paint| paint.resolve(theme)),
            border,
            radius: layer.radius.map(|token| theme.radius(token)).unwrap_or(0.0),
            font_size,
            line_height,
            weight: layer.weight.unwrap_or(400),
            opacity: layer.opacity.unwrap_or(1.0),
            clip: layer.clip,
        }
    }
}

/// Parse error with an optional closest-match suggestion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub class: String,
    pub full: String,
    pub message: String,
    pub suggestion: Option<String>,
}

impl ParseError {
    fn new(class: impl Into<String>, message: impl Into<String>) -> Self {
        let class = class.into();
        let suggestion = suggest(&class);
        Self {
            full: class.clone(),
            class,
            message: message.into(),
            suggestion,
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "class `{}`: {}", self.full, self.message)?;
        if let Some(suggestion) = &self.suggestion {
            write!(f, "; did you mean `{suggestion}`?")?;
        }
        Ok(())
    }
}

impl std::error::Error for ParseError {}

fn parse_class(class: &str, layer: &mut Layer) -> Result<(), ParseError> {
    if let Some(value) = class.strip_prefix("p-") {
        let size = spacing(value).ok_or_else(|| ParseError::new(class, "unknown spacing value"))?;
        set_padding(layer, PaddingSide::All, size);
        return Ok(());
    }
    if let Some(value) = class.strip_prefix("px-") {
        let size = spacing(value).ok_or_else(|| ParseError::new(class, "unknown spacing value"))?;
        set_padding(layer, PaddingSide::X, size);
        return Ok(());
    }
    if let Some(value) = class.strip_prefix("py-") {
        let size = spacing(value).ok_or_else(|| ParseError::new(class, "unknown spacing value"))?;
        set_padding(layer, PaddingSide::Y, size);
        return Ok(());
    }
    for (prefix, side) in [
        ("pt-", PaddingSide::Top),
        ("pr-", PaddingSide::Right),
        ("pb-", PaddingSide::Bottom),
        ("pl-", PaddingSide::Left),
    ] {
        if let Some(value) = class.strip_prefix(prefix) {
            let size =
                spacing(value).ok_or_else(|| ParseError::new(class, "unknown spacing value"))?;
            set_padding(layer, side, size);
            return Ok(());
        }
    }
    if let Some(value) = class.strip_prefix("gap-") {
        layer.gap = Some(spacing(value).ok_or_else(|| ParseError::new(class, "unknown gap"))?);
        return Ok(());
    }
    if class == "w-full" {
        layer.width = Some(Dimension::percent(100.0));
        return Ok(());
    }
    if let Some(value) = class.strip_prefix("max-w-") {
        layer.max_width = Some(match value {
            "xs" => Dimension::length(320.0),
            "sm" => Dimension::length(384.0),
            "md" => Dimension::length(448.0),
            "lg" => Dimension::length(512.0),
            "xl" => Dimension::length(576.0),
            "2xl" => Dimension::length(672.0),
            _ => Dimension::length(
                spacing(value).ok_or_else(|| ParseError::new(class, "unknown max width"))?,
            ),
        });
        return Ok(());
    }
    if let Some(value) = class.strip_prefix("w-") {
        layer.width = Some(Dimension::length(
            spacing(value).ok_or_else(|| ParseError::new(class, "unknown width"))?,
        ));
        return Ok(());
    }
    if let Some(value) = class.strip_prefix("h-") {
        layer.height = Some(Dimension::length(
            spacing(value).ok_or_else(|| ParseError::new(class, "unknown height"))?,
        ));
        return Ok(());
    }
    if class == "flex-1" {
        layer.flex_grow = Some(1.0);
        return Ok(());
    }
    if class == "flex-row" {
        layer.direction = Some(FlexDirection::Row);
        return Ok(());
    }
    if class == "flex-col" {
        layer.direction = Some(FlexDirection::Column);
        return Ok(());
    }
    if let Some(value) = class.strip_prefix("rounded-") {
        layer.radius = Some(match value {
            "sm" => RadiusToken::Sm,
            "md" => RadiusToken::Md,
            "lg" => RadiusToken::Lg,
            "xl" => RadiusToken::Xl,
            "full" => RadiusToken::Full,
            _ => return Err(ParseError::new(class, "unknown radius")),
        });
        return Ok(());
    }
    if let Some(value) = class.strip_prefix("bg-") {
        layer.background =
            Some(Paint::Token(token(value).ok_or_else(|| {
                ParseError::new(class, "unknown background token")
            })?));
        return Ok(());
    }
    if let Some(value) = class.strip_prefix("text-") {
        if let Some(token) = type_token(value) {
            layer.font_size = Some(token);
            return Ok(());
        }
        if let Some(token) = text_token(value) {
            layer.text = Some(Paint::Token(token));
            return Ok(());
        }
        return Err(ParseError::new(class, "unknown text size or color"));
    }
    if class == "border" {
        layer.border_width = Some(1.0);
        return Ok(());
    }
    if let Some(value) = class.strip_prefix("border-") {
        let token = match value {
            "default" => Some(Token::Border),
            "strong" => Some(Token::BorderStrong),
            _ => token(value),
        }
        .ok_or_else(|| ParseError::new(class, "unknown border token"))?;
        layer.border_color = Some(Paint::Token(token));
        layer.border_width = Some(1.0);
        return Ok(());
    }
    if let Some(value) = class.strip_prefix("font-") {
        layer.weight = Some(match value {
            "normal" => 400,
            "medium" => 500,
            "semibold" => 600,
            "bold" => 700,
            _ => return Err(ParseError::new(class, "unknown font weight")),
        });
        return Ok(());
    }
    if class == "overflow-hidden" {
        layer.clip = true;
        return Ok(());
    }
    if let Some(value) = class.strip_prefix("opacity-") {
        let value: u8 = value
            .parse()
            .map_err(|_| ParseError::new(class, "opacity must be 0-100"))?;
        if value > 100 {
            return Err(ParseError::new(class, "opacity must be 0-100"));
        }
        layer.opacity = Some(value as f32 / 100.0);
        return Ok(());
    }

    Err(ParseError::new(class, "unknown class"))
}

enum PaddingSide {
    All,
    X,
    Y,
    Top,
    Right,
    Bottom,
    Left,
}

fn set_padding(layer: &mut Layer, side: PaddingSide, value: f32) {
    let mut padding = layer.padding.unwrap_or(EdgeInsets::ZERO);
    match side {
        PaddingSide::All => padding = EdgeInsets::all(value),
        PaddingSide::X => {
            padding.left = value;
            padding.right = value;
        }
        PaddingSide::Y => {
            padding.top = value;
            padding.bottom = value;
        }
        PaddingSide::Top => padding.top = value,
        PaddingSide::Right => padding.right = value,
        PaddingSide::Bottom => padding.bottom = value,
        PaddingSide::Left => padding.left = value,
    }
    layer.padding = Some(padding);
}

fn spacing(value: &str) -> Option<f32> {
    let units = match value {
        "0" => 0.0,
        "0.5" => 0.5,
        "1" => 1.0,
        "1.5" => 1.5,
        "2" => 2.0,
        "2.5" => 2.5,
        "3" => 3.0,
        "4" => 4.0,
        "5" => 5.0,
        "6" => 6.0,
        "8" => 8.0,
        "9" => 9.0,
        "10" => 10.0,
        "12" => 12.0,
        "16" => 16.0,
        "20" => 20.0,
        "24" => 24.0,
        "32" => 32.0,
        "40" => 40.0,
        "44" => 44.0,
        "48" => 48.0,
        "52" => 52.0,
        "56" => 56.0,
        "60" => 60.0,
        "64" => 64.0,
        "72" => 72.0,
        "80" => 80.0,
        "96" => 96.0,
        _ => return None,
    };
    Some(units * 4.0)
}

fn type_token(value: &str) -> Option<TypeToken> {
    match value {
        "xs" => Some(TypeToken::Xs),
        "sm" => Some(TypeToken::Sm),
        "base" => Some(TypeToken::Base),
        "lg" => Some(TypeToken::Lg),
        "xl" => Some(TypeToken::Xl),
        "2xl" => Some(TypeToken::Xl2),
        _ => None,
    }
}

fn token(value: &str) -> Option<Token> {
    match value {
        "surface" => Some(Token::Surface),
        "surface-raised" => Some(Token::SurfaceRaised),
        "surface-sunken" => Some(Token::SurfaceSunken),
        "surface-hover" => Some(Token::SurfaceHover),
        "surface-active" => Some(Token::SurfaceActive),
        "text" => Some(Token::Text),
        "text-muted" => Some(Token::TextMuted),
        "text-subtle" => Some(Token::TextSubtle),
        "text-inverse" => Some(Token::TextInverse),
        "border" => Some(Token::Border),
        "border-strong" => Some(Token::BorderStrong),
        "accent" => Some(Token::Accent),
        "accent-hover" => Some(Token::AccentHover),
        "accent-fg" => Some(Token::AccentFg),
        "danger" => Some(Token::Danger),
        "success" => Some(Token::Success),
        "warning" => Some(Token::Warning),
        "focus-ring" => Some(Token::FocusRing),
        "selection" => Some(Token::Selection),
        _ => None,
    }
}

fn text_token(value: &str) -> Option<Token> {
    match value {
        "default" => Some(Token::Text),
        "muted" => Some(Token::TextMuted),
        "subtle" => Some(Token::TextSubtle),
        "inverse" => Some(Token::TextInverse),
        "accent" => Some(Token::Accent),
        "accent-fg" => Some(Token::AccentFg),
        "danger" => Some(Token::Danger),
        "success" => Some(Token::Success),
        "warning" => Some(Token::Warning),
        _ => None,
    }
}

fn suggest(class: &str) -> Option<String> {
    const CANDIDATES: [&str; 30] = [
        "p-4",
        "px-4",
        "py-2",
        "pt-2",
        "gap-2",
        "gap-4",
        "w-full",
        "w-9",
        "h-9",
        "max-w-md",
        "flex-1",
        "flex-col",
        "rounded-md",
        "rounded-lg",
        "bg-surface",
        "bg-accent",
        "text-sm",
        "text-base",
        "text-muted",
        "text-default",
        "font-semibold",
        "border",
        "border-strong",
        "opacity-50",
        "hover:bg-surface-hover",
        "focus-visible:border-accent",
        "disabled:opacity-50",
        "selected:bg-accent",
        "p-6",
        "gap-6",
    ];
    CANDIDATES
        .iter()
        .map(|candidate| (levenshtein(class, candidate), *candidate))
        .filter(|(distance, _)| *distance <= 2)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, candidate)| candidate.to_owned())
}

fn levenshtein(a: &str, b: &str) -> usize {
    let b_chars: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b_chars.len()).collect();
    let mut current = vec![0; b_chars.len() + 1];
    for (i, a_char) in a.chars().enumerate() {
        current[0] = i + 1;
        for (j, b_char) in b_chars.iter().enumerate() {
            let cost = usize::from(a_char != *b_char);
            current[j + 1] = (previous[j] + cost)
                .min(previous[j + 1] + 1)
                .min(current[j] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b_chars.len()]
}

/// Common style types for applications.
pub mod prelude {
    pub use crate::{Color, State, Theme, Token};
}
