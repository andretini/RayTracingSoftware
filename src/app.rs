use shrimp_core::common::color::Color;
use shrimp_core::ui::layouts::flexible::FlexDirection;
use shrimp_core::ui::widgets::box_widget::BoxWidget;
use shrimp_core::ui::widgets::{WidgetNode, Widgets};
use shrimp_winit_vello_cpu::ShrimpUI;
use softbuffer::{Context, Surface};
use std::num::NonZeroU32;
use std::sync::Arc;
use shrimp_core::ui::widgets::section_widget::SectionWidget;
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalSize, Size};
use winit::event::{KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, OwnedDisplayHandle};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::window::{Window, WindowAttributes, WindowId};
use crate::objects::sphere::Sphere;
use crate::raytracer::RayTracer;
use crate::ui::ui;
use crate::vec3::Vec3;

pub struct State {
    window: Arc<Window>,
    surface: Surface<OwnedDisplayHandle, Arc<Window>>,

    tracer_image: Vec<u32>,
    tracer_size: (u32, u32),
    tracer_dirty: bool,

    tracer: RayTracer,
    shrimp_ui: ShrimpUI,
}

impl State {
    pub fn new(event_loop: &ActiveEventLoop) -> State {
        let attributes = WindowAttributes::default().with_inner_size(PhysicalSize::new(1800, 1200));

        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .expect("Failed to create window"),
        );

        let context =
            Context::new(event_loop.owned_display_handle()).expect("Failed to create context");
        let surface = Surface::new(&context, window.clone()).expect("Failed to create surface");
        let mut shrimp_ui = ShrimpUI::new();

        let roboto = include_bytes!("./assets/fonts/roboto/static/Roboto-Regular.ttf");
        shrimp_ui.shrimp_engine.font_manager.add_font_with_name("roboto", roboto.to_vec(), 0);

        let root = shrimp_ui
            .shrimp_engine
            .set_root(WidgetNode {
                widget: Widgets::Section(SectionWidget::new().size(1800.0, 1200.0).direction(FlexDirection::Row)),
                span: None,
                parent_data: Default::default(),
            })
            .expect("Root defined here");

        let mut tracer = RayTracer::new(1800.0/1200.0, 1800);

        tracer.world.add(Sphere::new(Vec3::new(0.0, 0.0, -1.0), 0.5));
        tracer.world.add(Sphere::new(Vec3::new(0.0, -100.5, -1.0), 100.0));

        ui(&mut shrimp_ui.shrimp_engine.get_widget_ctx(root, None, None), tracer.commands.clone());

        shrimp_ui.resize(1800, 1200);

        State {
            window,
            surface,
            shrimp_ui,
            tracer,
            tracer_image: Vec::new(),
            tracer_size: (1800, 1200),
            tracer_dirty: false,
        }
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
        let Some(state) = &mut self.state else {
            event_loop.exit();
            return;
        };

        state.shrimp_ui.handle_event(&event);
        if state.shrimp_ui.shrimp_engine.input_state.has_input() {
            state.window.request_redraw();
        }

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
                    let len = (width as usize) * (height as usize);

                    state.shrimp_ui.shrimp_engine.update_frame();
                    if state.tracer.process_commands() {
                        state.tracer_dirty = true;
                    }

                    if state.tracer_size != (width, height) || state.tracer_image.len() != len {
                        state.tracer.resize(width, height);
                        state.tracer_image.resize(len, 0);
                        state.tracer_size = (width, height);
                        state.tracer_dirty = true;
                    }

                    if state.tracer_dirty {
                        state.tracer.render(&mut state.tracer_image);
                        state.tracer_dirty = false;
                    }

                    buffer.copy_from_slice(&state.tracer_image);
                    state.shrimp_ui.render(buffer.as_mut());

                    buffer.present().unwrap();
                }
            }
            WindowEvent::Resized(size) => {
                if let (Some(width), Some(height)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                {
                    state.surface.resize(width, height).expect("failed to resize");
                    state.shrimp_ui.resize(width.get(), height.get());
                    state.tracer_dirty = true;
                    state.window.request_redraw();
                }
            }
            _ => {}
        }
    }
}
