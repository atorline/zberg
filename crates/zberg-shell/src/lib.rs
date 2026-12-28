//! M7a minimal shell: opens a winit window, renders the tree with
//! `zberg-render`, presents it through softbuffer, and routes pointer and
//! keyboard events into the core.
//!
//! The view is rebuilt once per redraw in a fresh scope. Focus, hover, and
//! press state are stored as tree paths (see [`state`]) so they survive
//! rebuilds, and are passed to the renderer as per-node states so
//! `hover:`, `active:`, `focus-visible:`, and `disabled:` variants work in the
//! running window.
//!
//! Not a production shell: clipboard, IME, file dialogs, multi-window, and
//! scroll wheel are M7b work.

#![deny(missing_docs)]

mod state;

use std::cell::RefCell;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};
use zberg_core::{
    Element, Key, Scope, Size, TextEngine, compute_layout, create_scope, dispatch_click,
    dispatch_key, dispose_scope, hit_test, with_scope,
};
use zberg_render::{RenderOptions, Renderer};
pub use zberg_style::Theme;

pub use state::{
    InteractionState, ResolvedState, ancestor_chain, element_at, nearest_focusable, path_of,
};

/// Window and theme configuration for [`run`].
pub struct ShellOptions {
    /// Window title.
    pub title: String,
    /// Initial window width in logical pixels.
    pub width: u32,
    /// Initial window height in logical pixels.
    pub height: u32,
    /// Theme used to resolve style tokens.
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

/// Window event type carrying AccessKit adapter requests on the winit loop.
struct UserEvent(accesskit_winit::Event);

impl From<accesskit_winit::Event> for UserEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self(event)
    }
}

/// Run the app loop until the window closes. `build` is called once per redraw
/// inside a fresh scope; signals created outside `build` survive rebuilds.
pub fn run(
    build: impl Fn() -> Element + 'static,
    options: ShellOptions,
) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    let proxy = event_loop.create_proxy();
    let mut app = App {
        proxy,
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
        interaction: InteractionState::default(),
        shift: false,
        accesskit: None,
        a11y_update: Rc::new(RefCell::new(None)),
        last_a11y_tree: None,
        previous_a11y: None,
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
    /// Focused element in the current tree, refreshed after every rebuild.
    focused: Option<Element>,
    interaction: InteractionState,
    shift: bool,
    proxy: winit::event_loop::EventLoopProxy<UserEvent>,
    accesskit: Option<accesskit_winit::Adapter>,
    a11y_update: Rc<RefCell<Option<accesskit::TreeUpdate>>>,
    last_a11y_tree: Option<zberg_core::accesskit::AccessKitTree>,
    previous_a11y: Option<zberg_core::A11yNode>,
}

impl App {
    fn rebuild(&mut self) -> Element {
        if let Some((scope, _)) = self.current.take() {
            dispose_scope(scope);
        }
        let scope = create_scope();
        let root = with_scope(scope, || (self.build)());
        self.current = Some((scope, root));
        root
    }

    fn current_root(&self) -> Option<Element> {
        self.current.as_ref().map(|(_, root)| *root)
    }

    fn request_redraw(&self) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn draw(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let size = window.inner_size();
        let (pw, ph) = (size.width.max(240), size.height.max(160));
        let scale = window.scale_factor() as f32;
        let logical = (pw as f32 / scale, ph as f32 / scale);

        let root = self.rebuild();
        if compute_layout(root, Size::new(logical.0, logical.1), &mut self.engine).is_err() {
            return;
        }
        // Recompute hover from the pointer position against the new tree.
        let hovered = hit_test(root, self.cursor.0 as f32, self.cursor.1 as f32);
        self.interaction.set_hover(root, hovered);
        let resolved = self.interaction.resolve(root);
        self.focused = resolved.focused;

        self.publish_accessibility(root, resolved.focused);

        let options = RenderOptions::new(pw, ph)
            .scale(1.0)
            .node_states(resolved.states);
        let pixmap = self.renderer.render(root, &self.options.theme, &options);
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

    fn refresh_focus(&mut self) {
        if let Some(root) = self.current_root() {
            self.focused = self.interaction.resolve(root).focused;
        }
    }

    /// Build the AccessKit tree for the current frame, log live-region
    /// announcements when `ZBERG_A11Y_LOG` is set, and push the update to the
    /// platform adapter when assistive technology is active.
    fn publish_accessibility(&mut self, root: Element, focused: Option<Element>) {
        let tree = zberg_core::accesskit::build(root, focused);
        let announcements = zberg_core::live_announcements(self.previous_a11y.as_ref(), &tree.a11y);
        if !announcements.is_empty() && std::env::var_os("ZBERG_A11Y_LOG").is_some() {
            for announcement in &announcements {
                eprintln!(
                    "[zberg a11y] announce ({:?}): {}",
                    announcement.politeness, announcement.message
                );
            }
        }
        self.previous_a11y = Some(tree.a11y.clone());
        *self.a11y_update.borrow_mut() = Some(tree.update.clone());
        self.last_a11y_tree = Some(tree);
        if let Some(adapter) = self.accesskit.as_mut() {
            let cell = self.a11y_update.clone();
            adapter.update_if_active(move || {
                cell.borrow()
                    .clone()
                    .expect("accessibility tree is built before update")
            });
        }
    }

    fn handle_a11y_action(&mut self, action: accesskit::Action, target: accesskit::NodeId) {
        let Some(root) = self.current_root() else {
            return;
        };
        let Some(element) = self
            .last_a11y_tree
            .as_ref()
            .and_then(|tree| tree.element(target))
        else {
            return;
        };
        match action {
            accesskit::Action::Click => {
                self.interaction.focus_from_pointer(root, element);
                self.refresh_focus();
                zberg_core::activate(element);
                self.request_redraw();
            }
            accesskit::Action::Focus => {
                self.interaction.focused_path = path_of(root, element);
                self.interaction.focus_visible = true;
                self.refresh_focus();
                self.request_redraw();
            }
            _ => {}
        }
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attrs = Window::default_attributes()
            .with_title(self.options.title.clone())
            .with_inner_size(LogicalSize::new(
                self.options.width as f64,
                self.options.height as f64,
            ))
            // AccessKit requires the adapter to exist before the window is
            // first shown, so create it hidden and reveal it afterwards.
            .with_visible(false);
        let window = Arc::new(event_loop.create_window(attrs).expect("window"));
        let context = softbuffer::Context::new(window.clone()).expect("softbuffer context");
        let surface = softbuffer::Surface::new(&context, window.clone()).expect("surface");
        self.scale = window.scale_factor() as f32;
        let proxy = self.proxy.clone();
        self.accesskit = Some(accesskit_winit::Adapter::with_event_loop_proxy(
            event_loop, &window, proxy,
        ));
        window.set_visible(true);
        self.window = Some(window);
        self.surface = Some(surface);
        event_loop.set_control_flow(ControlFlow::Wait);
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: UserEvent) {
        use accesskit_winit::WindowEvent as AkEvent;
        match event.0.window_event {
            AkEvent::InitialTreeRequested => {
                if let Some(adapter) = self.accesskit.as_mut() {
                    let cell = self.a11y_update.clone();
                    adapter.update_if_active(move || {
                        cell.borrow()
                            .clone()
                            .expect("accessibility tree is built before update")
                    });
                }
            }
            AkEvent::ActionRequested(request) => {
                self.handle_a11y_action(request.action, request.target_node);
            }
            AkEvent::AccessibilityDeactivated => {}
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if let (Some(window), Some(adapter)) = (self.window.clone(), self.accesskit.as_mut()) {
            adapter.process_event(&window, &event);
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::ModifiersChanged(modifiers) => {
                self.shift = modifiers.state().shift_key();
            }
            WindowEvent::Resized(_) => self.request_redraw(),
            WindowEvent::CursorMoved { position, .. } => {
                let next = (
                    position.x / self.scale as f64,
                    position.y / self.scale as f64,
                );
                if next != self.cursor {
                    self.cursor = next;
                    if let Some(root) = self.current_root() {
                        let before = self.interaction.hovered_path.clone();
                        let hit = hit_test(root, self.cursor.0 as f32, self.cursor.1 as f32);
                        self.interaction.set_hover(root, hit);
                        if before != self.interaction.hovered_path {
                            self.request_redraw();
                        }
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => {
                if self.interaction.hovered_path.is_some() {
                    self.interaction.hovered_path = None;
                    self.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(root) = self.current_root() {
                    let (x, y) = (self.cursor.0 as f32, self.cursor.1 as f32);
                    let hit = hit_test(root, x, y);
                    self.interaction.set_pressed(root, hit);
                    if let Some(hit) = hit {
                        self.interaction.focus_from_pointer(root, hit);
                        self.interaction.set_hover(root, Some(hit));
                    }
                    self.refresh_focus();
                    dispatch_click(root, x, y);
                    self.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                if self.interaction.pressed_path.take().is_some() {
                    self.request_redraw();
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
                    if let Some(root) = self.current_root() {
                        self.interaction
                            .move_focus(root, if self.shift { -1 } else { 1 });
                        self.refresh_focus();
                        self.request_redraw();
                    }
                    return;
                }
                let visibility_changed = !self.interaction.focus_visible;
                if self.focused.is_some() {
                    self.interaction.focus_visible = true;
                }
                let handled = self.focused.is_some_and(|target| dispatch_key(target, key));
                if handled || (visibility_changed && self.focused.is_some()) {
                    self.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.draw(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if self.current.is_none() {
            self.request_redraw();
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
