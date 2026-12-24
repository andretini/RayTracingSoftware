use crate::color::Color;
use crate::ray::Ray;
use crate::vec3::{Point, Vec3};

pub fn scanline(buffer: &mut [u32], width: usize, height: usize ) {
    let aspect_ratio = 16.0 / 9.0;

    let image_width = width;
    // Calculate the image height, and ensure that it's at least 1.
    let mut image_height = (image_width as f32 / aspect_ratio) as usize;
    image_height = image_height.max(1);

    // Camera

    let focal_length = 1.0;
    let viewport_height = 2.0;
    let viewport_width = viewport_height * (image_width as f64 / image_height as f64);
    let camera_center = Point::new(0.0, 0.0, 0.0);

    // Calculate the vectors across the horizontal and down the vertical viewport edges.
    let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
    let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

    // Calculate the horizontal and vertical delta vectors from pixel to pixel.
    let pixel_delta_u = viewport_u / image_width as f64;
    let pixel_delta_v = viewport_v / image_height as f64;

    // Calculate the location of the upper left pixel.
    let viewport_upper_left = camera_center - Vec3::new(0.0, 0.0, focal_length) - viewport_u/2.0 - viewport_v/2.0;
    let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

    println!("image_width: {}, image_height: {}", width, height);

    for y in 0..height {
        println!("Scanlines remaining: {}", height - y);
        for x in 0..width {
            let index = y * width + x;

            let pixel_center = pixel00_loc + (x as f64 * pixel_delta_u) + (y as f64 * pixel_delta_v);
            let ray_direction = pixel_center - camera_center;

            let ray = Ray::new(camera_center, ray_direction);
            let pixel_color = ray_color(&ray);

            buffer[index as usize] = pixel_color.write_color();
        }
    }

    println!("Done");

}

pub fn ray_color(ray: &Ray) -> Color {
    let t = hit_sphere(&Point::new(0.0, 0.0, -1.0), 0.5, ray);
    if t > 0.0 {
        let n = (ray.at(t) - Vec3::new(0.0, 0.0, -1.0)).unit_vector();
        return Color(0.5 * Vec3::new(n.x+ 1.0, n.y + 1.0, n.z + 1.0));
    }

    let unit_direction = ray.direction().unit_vector();
    let a = 0.5 * (unit_direction.y() + 1.0);

    Color( (1.0 - a) * Vec3::new(1.0, 1.0, 1.0) + a * Vec3::new(0.5, 0.7, 1.0) )
}

pub fn hit_sphere(center: &Vec3, radius: f64, ray: &Ray) -> f64 {
    let oc = *center - ray.origin();

    let a = &ray.direction().length_squared();
    let h = Vec3::dot(&ray.direction(), &oc);
    let c = &oc.length_squared() - radius * radius;

    let discriminant = h * h - a * c;

    if discriminant < 0.0 {
        -1.0
    } else {
        (h - discriminant.sqrt() ) / a
    }
}