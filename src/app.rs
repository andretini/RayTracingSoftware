use softbuffer::{Buffer, Context, Surface};
use std::num::NonZeroU32;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalSize, Size};
use winit::event::{KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, OwnedDisplayHandle};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::window::{Window, WindowAttributes, WindowId};
use crate::color::Color;
use crate::scanline::scanline;

pub struct State {
    window: Arc<Window>,
    surface: Surface<OwnedDisplayHandle, Arc<Window>>,
}

impl State {
    pub fn new(event_loop: &ActiveEventLoop) -> State {
        let attributes = WindowAttributes::default().with_inner_size(PhysicalSize::new(1800, 1200));

        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .expect("Failed to create window"),
        );

        let context = Context::new(event_loop.owned_display_handle()).expect("Failed to create context");
        let surface = Surface::new(&context, window.clone()).expect("Failed to create surface");

        State { window, surface }
    }
}
pub struct App {
    pub state: Option<State>,
}

impl App {
    pub fn new() -> Self {
        Self { state: None }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.state = Some(State::new(event_loop));
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(state) = &mut self.state else { return };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        ..
                    },
                ..
            } => {
                if KeyCode::Escape == code {
                    event_loop.exit()
                }
            }
            WindowEvent::RedrawRequested => {
                if let Ok(mut buffer) = state.surface.buffer_mut() {
                    let width = buffer.width().get();
                    let height = buffer.height().get();
                    scanline(buffer.as_mut() , width as usize, height as usize );
                    buffer.present().unwrap();
                }
            }
            WindowEvent::Resized(size) => {
                if let (Some(width), Some(height)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                {
                    state
                        .surface
                        .resize(width, height)
                        .expect("failed to resize");
                }
            }
            _ => {}
        }
    }
}
