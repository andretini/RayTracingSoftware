use crate::interval::Interval;
use crate::objects::{HitRecord, Hittable};
use crate::ray::Ray;

pub struct HittableList {
    pub objects: Vec<Box<dyn Hittable>>,
}

impl HittableList {
    pub fn new() -> HittableList {
        Self {
            objects: Vec::new(),
        }
    }

    pub fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        let mut closest_so_far = interval.max;
        let mut closest_hit: Option<HitRecord> = None;

        for object in self.objects.iter() {
            if let Some(record) = object.hit(ray, Interval::new(interval.min, closest_so_far)) {
                closest_so_far = record.t;
                closest_hit = Some(record);
            }
        }

        closest_hit
    }

    pub fn add(&mut self, object: impl Hittable + 'static) {
        self.objects.push(Box::new(object));
    }

    pub fn add_boxed(&mut self, object: Box<dyn Hittable>) {
        self.objects.push(object);
    }
}
impl Hittable for HittableList {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        self.hit(ray, interval)
    }
}