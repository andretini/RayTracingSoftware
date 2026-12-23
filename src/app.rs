use softbuffer::{Buffer, Context, Surface};
use std::num::NonZeroU32;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::{KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, OwnedDisplayHandle};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::window::{Window, WindowAttributes, WindowId};

pub struct State {
    window: Arc<Window>,
    surface: Surface<OwnedDisplayHandle, Arc<Window>>,
}

impl State {
    pub fn new(event_loop: &ActiveEventLoop) -> State {
        let window = Arc::new(
            event_loop
                .create_window(WindowAttributes::default())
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

                    for y in 0..height {
                        println!("Scanlines remaining: {}", height - y);
                        for x in 0..width {
                            let index = y * width + x;

                            let r = x as f64 / (width as f64 - 1.0);
                            let g = y as f64 / (height as f64 - 1.0);
                            let b = 0.0;

                            let red = (r * 255.999) as u32;
                            let green = (g * 255.99) as u32;
                            let blue = (b * 255.99) as u32;

                            buffer[index as usize] = blue | (green << 8) | (red << 16);
                        }
                    }

                    println!("Done");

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
