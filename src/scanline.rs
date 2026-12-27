use rand::random;
use crate::camera::Camera;
use crate::objects::list::HittableList;
use crate::objects::sphere::Sphere;
use crate::vec3::Vec3;

pub fn scanline(buffer: &mut [u32], width: usize, height: usize ) {
    let aspect_ratio = width as f64 / height as f64;
    let mut camera = Camera::new(width as u32, aspect_ratio, 3);

    println!("image_width: {}, image_height: {}", width, height);

    let mut hittable_list: HittableList = HittableList::new();
    hittable_list.add(Sphere::new(Vec3::new(0.0, 0.0, -1.0), 0.5));
    hittable_list.add(Sphere::new(Vec3::new(0.0, -100.5, -1.0), 100.0));

    camera.render(&hittable_list, buffer);

    println!("Done");
}
