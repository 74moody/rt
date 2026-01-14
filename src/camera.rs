use crate::{ray::Ray, vec3::Vec3};

#[derive(Clone, Debug)]
pub struct Camera {
    origin: Vec3,
    lower_left: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    /// Build a classic pinhole camera using lookfrom/lookat.
    ///
    /// vfov_deg: vertical field of view in degrees.
    pub fn look_at(
        lookfrom: Vec3,
        lookat: Vec3,
        vup: Vec3,
        vfov_deg: f64,
        aspect: f64,
    ) -> Self {
        let theta = vfov_deg.to_radians();
        let h = (theta * 0.5).tan();
        let viewport_height = 2.0 * h;
        let viewport_width = aspect * viewport_height;

        let w = (lookfrom - lookat).normalize();
        let u = vup.cross(w).normalize();
        let v = w.cross(u);

        let origin = lookfrom;
        let horizontal = u * viewport_width;
        let vertical = v * viewport_height;
        let lower_left = origin - horizontal * 0.5 - vertical * 0.5 - w;

        Self {
            origin,
            lower_left,
            horizontal,
            vertical,
        }
    }

    /// u,v in [0,1], where (0,0) is lower-left of viewport.
    pub fn ray(&self, u: f64, v: f64) -> Ray {
        let dir = (self.lower_left + self.horizontal * u + self.vertical * v) - self.origin;
        Ray::new(self.origin, dir)
    }
}
