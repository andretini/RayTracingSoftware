use rand::random;
use crate::color::Color;
use crate::interval::Interval;
use crate::objects::Hittable;
use crate::ray::Ray;
use crate::vec3::{Point, Vec3};

pub struct Camera {
    pub aspect_ratio: f64,

    pub width: u32,
    height: u32,

    render_height: usize,
    render_width: usize,

    center: Point,

    focal_length: f64,

    pixel00_loc: Vec3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,

    max_depth: usize,

    samples_per_pixel: u32,
    pub anti_alias: bool,
    pub pixel_size: usize,
}

impl Camera {
    pub fn new(width: u32, aspect_ratio: f64, pixel_size: usize) -> Self {
        let pixel_size = pixel_size.max(1);

        let height = (width as f64 / aspect_ratio).max(1.0) as u32;

        let center = Vec3::ZERO;

        let focal_length = 1.0;

        let viewport_height = 2.0;
        let viewport_width = viewport_height * (width as f64/height as f64);

        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);


        let render_width = (width as usize).div_ceil(pixel_size);
        let render_height = (height as usize).div_ceil(pixel_size);

        let pixel_delta_u = viewport_u / render_width as f64;
        let pixel_delta_v = viewport_v / render_height as f64;

        // Calculate the location of the upper left pixel.
        let viewport_upper_left = center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
        let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

        Self {
            aspect_ratio,
            width,
            height,
            render_height,
            render_width,
            center,
            focal_length,
            pixel00_loc,
            pixel_delta_u,
            pixel_delta_v,
            max_depth: 3,
            samples_per_pixel: 4,
            anti_alias: true,
            pixel_size,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;

        self.aspect_ratio = width as f64 / height as f64;

        self.sync_sizes()
    }

    pub fn set_pixel_size(&mut self, pixel_size: usize) {
        self.pixel_size = pixel_size;

        self.sync_sizes();
    }

    pub fn set_aspect_ratio(&mut self, aspect_ratio: f64) {
        self.aspect_ratio = aspect_ratio;
    }

    pub fn sync_sizes(&mut self) {
        self.height = (self.width as f64 / self.aspect_ratio).max(1.0) as u32;

        let viewport_height = 2.0;
        let viewport_width = viewport_height * (self.width as f64/ self.height as f64);

        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

        self.render_width = (self.width as usize).div_ceil(self.pixel_size);
        self.render_height = (self.height as usize).div_ceil(self.pixel_size);

        self.pixel_delta_u = viewport_u / self.render_width as f64;
        self.pixel_delta_v = viewport_v / self.render_height as f64;

        let viewport_upper_left = self.center - Vec3::new(0.0, 0.0, self.focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
        self.pixel00_loc = viewport_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);

    }

    pub fn set_samples_per_pixel(&mut self, samples_per_pixel: u32) {
        self.samples_per_pixel = samples_per_pixel;
    }

    pub fn render(&self, world: &dyn Hittable, buffer: &mut [u32]) {
        for y in 0..self.render_height {
            for x in 0..self.render_width {
                let mut pixel_color = Color::new(0.0, 0.0, 0.0);

                if self.anti_alias {
                    for _ in 0..self.samples_per_pixel {
                        let ray = self.get_ray(x as u32, y as u32);
                        pixel_color.0 += Self::ray_color(&ray, self.max_depth, world).0
                    }

                    pixel_color.0 *= 1.0 / self.samples_per_pixel as f64;
                }
                else {
                    let ray = self.get_ray(x as u32, y as u32);

                    pixel_color = Self::ray_color(&ray, self.max_depth, world)
                }

                let color = pixel_color.write_color();

                let x0 = x * self.pixel_size;
                let y0 = y * self.pixel_size;
                let x1 = (x0 + self.pixel_size).min(self.width as usize);
                let y1 = (y0 + self.pixel_size).min(self.height as usize);

                for dy in y0..y1 {
                    let row = dy * self.width as usize;
                    buffer[row + x0..row + x1].fill(color);
                }
            }
        }
    }

    fn ray_color(ray: &Ray, depth: usize, world: &dyn Hittable) -> Color {
        if depth <= 0 {
            return Color::new(0.0, 0.0, 0.0);
        }

        let record = world.hit(ray, Interval::new(0.001, f64::MAX));

        if let Some(hit) = record {
            let direction = hit.normal + Vec3::random_unit_vector();
            return Color(0.1 * Self::ray_color(&Ray::new(hit.point, direction), depth - 1, world).0 );
        }

        let unit_direction = ray.direction().unit_vector();
        let a = 0.5 * (unit_direction.y() + 1.0);

        Color( (1.0 - a) * Vec3::new(1.0, 1.0, 1.0) + a * Vec3::new(0.5, 0.7, 1.0) )
    }

    fn get_ray(&self, x: u32, y: u32) -> Ray {
        let offset = if self.anti_alias { sample_square() } else { Vec3::ZERO };

        let pixel_sample = self.pixel00_loc +
            ((x as f64 + offset.x() ) * self.pixel_delta_u) +
            ((y as f64 + offset.y()) * self.pixel_delta_v);

        let ray_origin = self.center;
        let ray_direction = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_direction)
    }
}

fn sample_square() -> Vec3 {
    Vec3::new(random::<f64>() - 0.5, random::<f64>() - 0.5, 0.0)
}

