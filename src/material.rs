use crate::vec3::Vec3;

#[derive(Clone, Debug)]
pub enum Texture {
    Solid(Vec3),
    Checker {
        a: Vec3,
        b: Vec3,
        scale: f64,
    },
}

impl Texture {
    pub fn color_at(&self, p: Vec3) -> Vec3 {
        match *self {
            Texture::Solid(c) => c,
            Texture::Checker { a, b, scale } => {
                // Simple checker on XZ plane (works great for planes).
                let sx = (p.x * scale).floor() as i64;
                let sz = (p.z * scale).floor() as i64;
                if (sx + sz) & 1 == 0 { a } else { b }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Material {
    pub texture: Texture,
    pub ambient: f64,
    pub diffuse: f64,
    /// 0..1 reflectivity for mirror-like reflection (bonus).
    pub reflectivity: f64,
}

impl Material {
    pub fn solid(color: Vec3) -> Self {
        Self {
            texture: Texture::Solid(color),
            ambient: 0.10,
            diffuse: 1.00,
            reflectivity: 0.0,
        }
    }

    pub fn with_reflectivity(mut self, r: f64) -> Self {
        self.reflectivity = r.clamp(0.0, 1.0);
        self
    }
    
    #[allow(dead_code)]
    pub fn with_ambient(mut self, a: f64) -> Self {
        self.ambient = a.max(0.0);
        self
    }

    #[allow(dead_code)]
    pub fn with_diffuse(mut self, d: f64) -> Self {
        self.diffuse = d.max(0.0);
        self
    }

    pub fn color_at(&self, p: Vec3) -> Vec3 {
        self.texture.color_at(p)
    }
}
