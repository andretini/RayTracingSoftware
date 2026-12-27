use crate::interval::Interval;
use crate::vec3::Vec3;

#[derive(Copy, Clone)]
pub struct Color(pub Vec3);

impl Color {
    pub fn new(r: f64, g: f64, b: f64) -> Color {
        Self (Vec3::new(r, g, b))
    }

    pub fn red(&self) -> f64 {
        self.0.x
    }
    pub fn green(&self) -> f64 {
        self.0.y
    }
    pub fn blue(&self) -> f64 {
        self.0.z
    }
    
    pub fn write_color(&self) -> u32{
        let r = self.0.x;
        let g = self.0.y;
        let b = self.0.z;

        let interval = Interval::new(0.000, 0.999);
        let red =   (256.0 * interval.clamp(r)) as u32;
        let green = (256.0 * interval.clamp(g)) as u32;
        let blue =  (256.0 * interval.clamp(b)) as u32;

        blue | (green << 8) | (red << 16)
    }
}