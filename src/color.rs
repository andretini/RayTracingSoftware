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
        let r = linear_to_gamma(self.0.x);
        let g = linear_to_gamma(self.0.y);
        let b = linear_to_gamma(self.0.z);

        let interval = Interval::new(0.000, 0.999);
        let red =   (256.0 * interval.clamp(r)) as u32;
        let green = (256.0 * interval.clamp(g)) as u32;
        let blue =  (256.0 * interval.clamp(b)) as u32;

        blue | (green << 8) | (red << 16)
    }
}


fn linear_to_gamma(c: f64) -> f64{
    if c > 0.0 {
        c.sqrt()
    }
    else {
        0.0
    }
}