//! M7a minimal shell: opens a winit window, renders the tree with
//! `zberg-render`, presents it through softbuffer, and routes pointer clicks to
//! `dispatch_click`. The view is rebuilt once per redraw in a fresh scope.
//!
//! Not a production shell: no keyboard events, focus, clipboard, or damage
//! tracking yet.

use std::num::NonZeroU32;
use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};
use zberg_core::{
    Element, Key, Scope, Size, TextEngine, compute_layout, create_scope, dispatch_click,
    dispatch_key, dispose_scope, focusables, hit_test, parent, with_scope,
};
use zberg_render::{RenderOptions, Renderer};
pub use zberg_style::Theme;

pub struct ShellOptions {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub theme: Theme,
}

impl Default for ShellOptions {
    fn default() -> Self {
        Self {
            title: "Zberg".into(),
            width: 360,
            height: 240,
            theme: Theme::light(),
        }
    }
}

/// Run the app loop until the window closes. `build` is called once per redraw
/// inside a fresh scope; signals created outside `build` survive rebuilds.
pub fn run(
    build: impl Fn() -> Element + 'static,
    options: ShellOptions,
) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = App {
        build: Box::new(build),
        options,
        window: None,
        surface: None,
        renderer: Renderer::new(),
        engine: zberg_render::text_engine(),
        current: None,
        cursor: (0.0, 0.0),
        scale: 1.0,
        focused: None,
        focusables: Vec::new(),
        shift: false,
    };
    event_loop.run_app(&mut app)?;
    Ok(())
}

struct App {
    build: Box<dyn Fn() -> Element>,
    options: ShellOptions,
    window: Option<Arc<Window>>,
    surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
    renderer: Renderer,
    engine: TextEngine,
    current: Option<(Scope, Element)>,
    cursor: (f64, f64),
    scale: f32,
    focused: Option<Element>,
    focusables: Vec<Element>,
    shift: bool,
}

impl App {
    fn rebuild(&mut self) -> Option<Element> {
        if let Some((scope, _)) = self.current.take() {
            dispose_scope(scope);
        }
        let scope = create_scope();
        let root = with_scope(scope, || (self.build)());
        self.current = Some((scope, root));
        Some(root)
    }

    fn draw(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let size = window.inner_size();
        let (pw, ph) = (size.width.max(240), size.height.max(160));
        let scale = window.scale_factor() as f32;
        let logical = (pw as f32 / scale, ph as f32 / scale);

        let Some(root) = self.rebuild() else {
            return;
        };
        self.focusables = focusables(root);
        if self
            .focused
            .is_none_or(|focused| !self.focusables.contains(&focused))
        {
            self.focused = self.focusables.first().copied();
        }
        if compute_layout(root, Size::new(logical.0, logical.1), &mut self.engine).is_err() {
            return;
        }
        let pixmap = self.renderer.render(
            root,
            &self.options.theme,
            &RenderOptions::new(pw, ph).scale(1.0),
        );
        let Some(surface) = self.surface.as_mut() else {
            return;
        };
        if let (Some(nw), Some(nh)) = (NonZeroU32::new(pw), NonZeroU32::new(ph)) {
            let _ = surface.resize(nw, nh);
        }
        if let Ok(mut buffer) = surface.buffer_mut() {
            let source = pixmap.data();
            let count = buffer.len().min(source.len() / 4);
            for index in 0..count {
                let px = &source[index * 4..index * 4 + 4];
                buffer[index] = ((px[0] as u32) << 16) | ((px[1] as u32) << 8) | px[2] as u32;
            }
            let _ = buffer.present();
        }
        self.scale = scale;
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attrs = Window::default_attributes()
            .with_title(self.options.title.clone())
            .with_inner_size(LogicalSize::new(
                self.options.width as f64,
                self.options.height as f64,
            ));
        let window = Arc::new(event_loop.create_window(attrs).expect("window"));
        let context = softbuffer::Context::new(window.clone()).expect("softbuffer context");
        let surface = softbuffer::Surface::new(&context, window.clone()).expect("surface");
        self.scale = window.scale_factor() as f32;
        self.window = Some(window);
        self.surface = Some(surface);
        event_loop.set_control_flow(ControlFlow::Wait);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::ModifiersChanged(modifiers) => {
                self.shift = modifiers.state().shift_key();
            }
            WindowEvent::Resized(_) => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (
                    position.x / self.scale as f64,
                    position.y / self.scale as f64,
                );
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(root) = self.current.as_ref().map(|(_, root)| *root) {
                    let (x, y) = (self.cursor.0 as f32, self.cursor.1 as f32);
                    if let Some(mut hit) = hit_test(root, x, y) {
                        loop {
                            if self.focusables.contains(&hit) {
                                self.focused = Some(hit);
                                break;
                            }
                            match parent(hit) {
                                Some(up) => hit = up,
                                None => break,
                            }
                        }
                    }
                    if dispatch_click(root, x, y)
                        && let Some(window) = &self.window
                    {
                        window.request_redraw();
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let Some(mut key) = map_key(&event.logical_key) else {
                    return;
                };
                if self.shift {
                    key = match key {
                        Key::Left => Key::SelectLeft,
                        Key::Right => Key::SelectRight,
                        Key::Home => Key::SelectHome,
                        Key::End => Key::SelectEnd,
                        other => other,
                    };
                }
                if key == Key::Tab {
                    if !self.focusables.is_empty() {
                        let len = self.focusables.len();
                        let next = self
                            .focusables
                            .iter()
                            .position(|focused| Some(*focused) == self.focused)
                            .map(|index| {
                                if self.shift {
                                    (index + len - 1) % len
                                } else {
                                    (index + 1) % len
                                }
                            })
                            .unwrap_or(0);
                        self.focused = Some(self.focusables[next]);
                        if let Some(window) = &self.window {
                            window.request_redraw();
                        }
                    }
                    return;
                }
                if let Some(target) = self.focused
                    && dispatch_key(target, key)
                    && let Some(window) = &self.window
                {
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.draw(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if self.current.is_none()
            && let Some(window) = &self.window
        {
            window.request_redraw();
        }
    }
}

fn map_key(key: &winit::keyboard::Key) -> Option<Key> {
    use winit::keyboard::{Key as WinitKey, NamedKey};
    match key {
        WinitKey::Named(NamedKey::Enter) => Some(Key::Enter),
        WinitKey::Named(NamedKey::Space) => Some(Key::Space),
        WinitKey::Named(NamedKey::Escape) => Some(Key::Escape),
        WinitKey::Named(NamedKey::Backspace) => Some(Key::Backspace),
        WinitKey::Named(NamedKey::Delete) => Some(Key::Delete),
        WinitKey::Named(NamedKey::ArrowLeft) => Some(Key::Left),
        WinitKey::Named(NamedKey::ArrowRight) => Some(Key::Right),
        WinitKey::Named(NamedKey::ArrowUp) => Some(Key::Up),
        WinitKey::Named(NamedKey::ArrowDown) => Some(Key::Down),
        WinitKey::Named(NamedKey::Home) => Some(Key::Home),
        WinitKey::Named(NamedKey::End) => Some(Key::End),
        WinitKey::Named(NamedKey::Tab) => Some(Key::Tab),
        WinitKey::Character(text) => text.chars().next().map(Key::Char),
        _ => None,
    }
}
