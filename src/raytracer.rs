use std::cell::RefCell;
use std::rc::Rc;
use crate::camera::Camera;
use crate::objects::Hittable;
use crate::objects::list::HittableList;

pub struct RayTracer {
    pub camera: Camera,
    pub world: HittableList,
    pub commands: Rc<RefCell<Vec<RayTracerCommand>>>
}

impl RayTracer {
    pub fn new(aspect_ratio: f64, width: u32) -> Self {
        Self {
            camera: Camera::new(width, aspect_ratio, 3),
            world: HittableList::new(),
            commands: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub fn render(&self, buffer: &mut [u32]) {
        self.camera.render(&self.world, buffer);
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.camera.resize(width, height);
    }

    pub fn process_commands(&mut self) -> bool {
        let mut dirty = false;

        for command in self.commands.take() {
            match command {
                RayTracerCommand::AddObject { object } => {
                    self.world.add_boxed(object);
                    dirty = true;
                }
            }
        }

        dirty
    }
}

pub enum RayTracerCommand {
    AddObject { object: Box<dyn Hittable>},
}

impl RayTracerCommand {
    pub fn add_object(object: impl Hittable + 'static) -> Self{
        Self::AddObject { object: Box::new(object) }
    }
}