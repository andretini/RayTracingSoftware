use crate::interval::Interval;
use crate::objects::{HitRecord, Hittable};
use crate::ray::Ray;
use crate::vec3::Vec3;

pub struct Sphere {
    center: Vec3,
    radius: f64,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f64) -> Self {
        Self { center, radius }
    }
}

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, interval: Interval) -> Option<HitRecord> {
        let oc = self.center - r.origin();

        let a = &r.direction().length_squared();
        let h = Vec3::dot(&r.direction(), &oc);
        let c = &oc.length_squared() - self.radius * self.radius;

        let discriminant = h * h - a * c;

        if discriminant < 0.0 {
            return None;
        }

        let sqrtd = discriminant.sqrt();
        let mut root = (h - sqrtd) / a;

        if root <= interval.min || interval.max <= root {
            root = (h + sqrtd) / a;
            if root <= interval.min || interval.max <= root {
                return None;
            }
        }

        let t = root;
        let point = r.at(t);

        let mut record = HitRecord {
            point,
            normal: Vec3::ZERO,
            t,
            front_face: false,
        };

        let normal = (point - self.center) / self.radius;
        record.set_face_normal(r, normal);

        Some(record)
    }
}