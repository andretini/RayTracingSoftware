use crate::vec3::Vec3;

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

        let red = (255.999 * r) as u32;
        let green = (255.999 * g) as u32;
        let blue = (255.999 * b) as u32;

        blue | (green << 8) | (red << 16)
    }
}