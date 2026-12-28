use winit::event_loop::{ControlFlow, EventLoop};
use crate::app::App;

pub mod app;
pub mod vec3;
pub mod color;
pub mod ray;
pub mod objects;
pub mod constants;
pub mod interval;
pub mod camera;
pub mod ui;
pub mod raytracer;

fn main() {
    let Ok(mut event_loop) = EventLoop::new() else { return };
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new();
    event_loop.run_app(&mut app).expect("failed to run app");
}
