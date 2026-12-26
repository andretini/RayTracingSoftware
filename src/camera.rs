use crate::color::Color;
use crate::interval::Interval;
use crate::objects::Hittable;
use crate::ray::Ray;
use crate::vec3::{Point, Vec3};

pub struct Camera {
    pub aspect_ratio: f64,

    pub width: u32,
    height: u32,

    center: Point,

    focal_length: f64,

    pixel00_loc: Vec3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,

}

impl Camera {
    pub fn new(width: u32, aspect_ratio: f64) -> Self {
        let height = (width as f64 / aspect_ratio).max(1.0) as u32;

        let center = Vec3::ZERO;

        let focal_length = 1.0;

        let viewport_height = 2.0;
        let viewport_width = viewport_height * (width as f64/height as f64);

        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

        let pixel_delta_u = viewport_u / width as f64;
        let pixel_delta_v = viewport_v / height as f64;

        // Calculate the location of the upper left pixel.
        let viewport_upper_left = center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
        let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

        Self {
            aspect_ratio,
            width,
            height,
            center,
            focal_length,
            pixel00_loc,
            pixel_delta_u,
            pixel_delta_v
        }
    }
    pub fn render(&self, world: &dyn Hittable, buffer: &mut [u32]) {
        for y in 0..self.height {
            println!("Scanlines remaining: {}", self.height - y);
            for x in 0..self.width {
                let index = (y * self.width + x )as usize;

                let pixel_center = self.pixel00_loc + (x as f64 * self.pixel_delta_u) + (y as f64 * self.pixel_delta_v);
                let ray_direction = pixel_center - self.center;
                let ray = Ray::new(self.center, ray_direction);
                let pixel_color = Self::ray_color(&ray, world);

                buffer[index] = pixel_color.write_color();
            }
        }
    }

    fn ray_color(ray: &Ray, world: &dyn Hittable) -> Color {
        let record = world.hit(ray, Interval::new(0.0, f64::MAX));

        if let Some(hit) = record {
            return Color(0.5 * (hit.normal + Vec3::new(1.0, 1.0, 1.0)));
        }

        let unit_direction = ray.direction().unit_vector();
        let a = 0.5 * (unit_direction.y() + 1.0);

        Color( (1.0 - a) * Vec3::new(1.0, 1.0, 1.0) + a * Vec3::new(0.5, 0.7, 1.0) )
    }
}