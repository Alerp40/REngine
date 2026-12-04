use std::{
    collections::HashSet,
    sync::Arc,
    time::{Duration, Instant},
};

use cgmath::Deg;
use winit::{
    application::ApplicationHandler,
    event::{
        DeviceEvent::{self, MouseMotion},
        ElementState, KeyEvent, MouseButton, WindowEvent,
    },
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    platform::pump_events::EventLoopExtPumpEvents,
    window::Window,
};

use crate::{
    camera::Camera,
    renderer::{self, Mesh, Renderer, Vertex},
};

pub struct Input {
    keys_held: HashSet<KeyCode>,
    mouse_buttons: HashSet<MouseButton>,
    mouse_delta: (f64, f64),
}

impl Input {
    fn new() -> Self {
        Self {
            keys_held: HashSet::new(),
            mouse_buttons: HashSet::new(),
            mouse_delta: (0.0, 0.0),
        }
    }
    pub fn keys_down(&self) -> &HashSet<KeyCode> {
        &self.keys_held
    }
    pub fn mouse_down(&self) -> &HashSet<MouseButton> {
        &self.mouse_buttons
    }
    pub fn is_button_down(&self, button: MouseButton) -> bool {
        self.mouse_buttons.contains(&button)
    }

    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.keys_held.contains(&key)
    }
    pub fn mouse_delta(&self) -> (f64, f64) {
        self.mouse_delta
    }

    pub(crate) fn reset_frame(&mut self) {
        self.mouse_delta = (0.0, 0.0)
    }
    pub(crate) fn on_key(&mut self, key: KeyCode, state: ElementState) {
        match state {
            ElementState::Pressed => {
                self.keys_held.insert(key);
            }
            ElementState::Released => {
                self.keys_held.remove(&key);
            }
        }
    }
    pub(crate) fn on_mouse(&mut self, dx: f64, dy: f64) {
        self.mouse_delta.0 += dx;
        self.mouse_delta.1 += dy;
    }
    pub(crate) fn on_mouse_button(&mut self, button: MouseButton, state: ElementState) {
        match state {
            ElementState::Pressed => {
                self.mouse_buttons.insert(button);
            }
            ElementState::Released => {
                self.mouse_buttons.remove(&button);
            }
        }
    }
}

struct AppState {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    camera: Camera,
    input: Input,
    should_close: bool,
}

impl AppState {
    fn new() -> Self {
        Self {
            window: None,
            renderer: None,
            camera: Camera::new((0.5, 5.0, 10.0), Deg(-90.0), Deg(-20.0)),
            input: Input::new(),
            should_close: false,
        }
    }
}

impl ApplicationHandler for AppState {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        #[allow(unused_mut)]
        let mut window_attributes = Window::default_attributes();
        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());
        window.set_cursor_visible(false);
        let size = window.inner_size();
        let _ = window
            .set_cursor_grab(winit::window::CursorGrabMode::Locked)
            .or_else(|_| window.set_cursor_grab(winit::window::CursorGrabMode::Confined));
        let mut renderer = pollster::block_on(renderer::Renderer::new(window.clone())).unwrap();
        renderer.resize(size.width, size.height);
        self.camera.resize_proj(size.width, size.height);
        self.renderer = Some(renderer);
        self.window = Some(window);
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => self.should_close = true,
            WindowEvent::Resized(size) => {
                self.camera.resize_proj(size.width, size.height);
                if let Some(state) = &mut self.renderer {
                    state.resize(size.width, size.height);
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state: key_state,
                        ..
                    },
                ..
            } => {
                if code == KeyCode::Escape && key_state == ElementState::Pressed {
                    self.should_close = true;
                } else {
                    self.input.on_key(code, key_state);
                }
            }
            WindowEvent::MouseInput {
                device_id,
                state,
                button,
            } => {
                self.input.on_mouse_button(button, state);
            }
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        match event {
            MouseMotion { delta: (dx, dy) } => self.input.on_mouse(dx, dy),
            _ => {}
        }
    }
}

pub struct Engine {
    event_loop: EventLoop<()>,
    state: AppState,
    last_frame: Instant,
}

impl Engine {
    pub fn start() -> anyhow::Result<Self> {
        let _ = env_logger::try_init();
        let mut event_loop = EventLoop::new()?;
        let mut app_state = AppState::new();
        while app_state.renderer.is_none() && !app_state.should_close {
            event_loop.pump_app_events(Some(Duration::from_millis(1)), &mut app_state);
        }
        if app_state.renderer.is_none() {
            anyhow::bail!("couldnt start up renderer");
        }
        Ok(Self {
            event_loop,
            state: app_state,
            last_frame: Instant::now(),
        })
    }

    pub fn next_frame(&mut self) -> Option<Duration> {
        self.state.input.reset_frame();
        self.event_loop
            .pump_app_events(Some(Duration::ZERO), &mut self.state);
        if self.state.should_close {
            return None;
        }
        let now = Instant::now();
        let dt = now - self.last_frame;
        self.last_frame = now;
        Some(dt)
    }
    pub fn upload_texture(&self, bytes: &[u8]) -> anyhow::Result<renderer::Texture> {
        self.state
            .renderer
            .as_ref()
            .expect("couldnt find renderer")
            .upload_texture(bytes)
    }

    pub fn input(&self) -> &Input {
        &self.state.input
    }
    pub fn camera(&mut self) -> &mut Camera {
        &mut self.state.camera
    }
    pub fn upload_mesh(&self, vertices: &[Vertex], indices: &[u32]) -> Mesh {
        self.state
            .renderer
            .as_ref()
            .expect("couldnt find renderer")
            .upload_mesh(vertices, indices)
    }
    pub fn render(&mut self, draws: &[(&Mesh, &renderer::Texture)]) -> anyhow::Result<()> {
        self.state
            .renderer
            .as_mut()
            .expect("couldnt find renderer")
            .render(draws, &self.state.camera)
    }
}
