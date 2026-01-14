use crate::{
    camera::Camera,
    material::{Material, Texture},
    objects::{HitRecord, Hittable, EPS},
    ray::{reflect, Ray},
    vec3::Vec3,
};
use std::sync::Arc;

pub struct PointLight {
    pub pos: Vec3,
    pub intensity: f64, // brightness scalar
    pub color: Vec3,    // usually white
}

pub struct Scene {
    pub objects: Vec<Box<dyn Hittable>>,
    pub light: PointLight,
    pub background_top: Vec3,
    pub background_bottom: Vec3,
}

impl Scene {
    pub fn new(light: PointLight) -> Self {
        Self {
            objects: Vec::new(),
            light,
            background_top: Vec3::new(0.70, 0.85, 1.00),
            background_bottom: Vec3::new(0.90, 0.95, 1.00),
        }
    }

    pub fn add(&mut self, obj: Box<dyn Hittable>) {
        self.objects.push(obj);
    }

    pub fn hit(&self, r: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest = t_max;
        let mut hit: Option<HitRecord> = None;
        for o in &self.objects {
            if let Some(rec) = o.hit(r, t_min, closest) {
                closest = rec.t;
                hit = Some(rec);
            }
        }
        hit
    }

    pub fn background(&self, dir: Vec3) -> Vec3 {
        // Simple vertical gradient
        let t = 0.5 * (dir.normalize().y + 1.0);
        self.background_bottom * (1.0 - t) + self.background_top * t
    }
}

/// Build required audit scenes (1..4), deterministic.
pub fn build_scene(
    scene_id: u32,
    width: u32,
    height: u32,
    reflect_flag: bool,
    texture_flag: bool,
) -> (Scene, Camera) {
    let aspect = width as f64 / height as f64;

    // Common materials
    let green = Arc::new(Material::solid(Vec3::new(0.55, 0.75, 0.35)));
    let gray = Arc::new(Material::solid(Vec3::new(0.75, 0.75, 0.75)));
    let red = Arc::new(Material::solid(Vec3::new(0.90, 0.25, 0.25)));
    let blue = Arc::new(Material::solid(Vec3::new(0.25, 0.35, 0.90)));

    // Optional reflective versions (only matters if --reflect is passed)
    let shiny_green = Arc::new(green.as_ref().clone().with_reflectivity(if reflect_flag { 0.35 } else { 0.0 }));
    let shiny_gray = Arc::new(gray.as_ref().clone().with_reflectivity(if reflect_flag { 0.15 } else { 0.0 }));
    let shiny_red = Arc::new(red.as_ref().clone().with_reflectivity(if reflect_flag { 0.05 } else { 0.0 }));

    // Plane texture optional
    let plane_mat: Arc<Material> = if texture_flag {
        Arc::new(Material {
            texture: Texture::Checker {
                a: Vec3::new(0.90, 0.90, 0.90),
                b: Vec3::new(0.20, 0.20, 0.20),
                scale: 2.0,
            },
            ambient: 0.10,
            diffuse: 1.0,
            reflectivity: if reflect_flag { 0.05 } else { 0.0 },
        })
    } else {
        shiny_gray.clone()
    };

    match scene_id {
        // 1) Scene with a sphere
        1 => {
            let light = PointLight {
                pos: Vec3::new(3.0, 5.0, 2.0),
                intensity: 1.20,
                color: Vec3::new(1.0, 1.0, 1.0),
            };
            let mut s = Scene::new(light);

            // Ground plane
            s.add(Box::new(crate::objects::Plane::new(
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                plane_mat.clone(),
            )));

            // Sphere
            s.add(Box::new(crate::objects::Sphere::new(
                Vec3::new(0.0, 0.0, -3.0),
                1.0,
                shiny_green.clone(),
            )));

            let cam = Camera::look_at(
                Vec3::new(0.0, 1.0, 2.5),
                Vec3::new(0.0, 0.0, -3.0),
                Vec3::new(0.0, 1.0, 0.0),
                45.0,
                aspect,
            );
            (s, cam)
        }

        // 2) Plane + cube with lower brightness than scene 1
        2 => {
            let light = PointLight {
                pos: Vec3::new(2.0, 4.0, 2.0),
                intensity: 0.65, // dimmer overall
                color: Vec3::new(1.0, 1.0, 1.0),
            };
            let mut s = Scene::new(light);

            s.add(Box::new(crate::objects::Plane::new(
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                plane_mat.clone(),
            )));

            s.add(Box::new(crate::objects::Cube::from_center_size(
                Vec3::new(0.0, 0.0, -3.0),
                1.6,
                shiny_red.clone(),
            )));

            let cam = Camera::look_at(
                Vec3::new(0.0, 1.2, 2.8),
                Vec3::new(0.0, 0.0, -3.0),
                Vec3::new(0.0, 1.0, 0.0),
                45.0,
                aspect,
            );
            (s, cam)
        }

        // 3) One of each object: cube + sphere + cylinder + plane
        3 => {
            let light = PointLight {
                pos: Vec3::new(4.0, 6.0, 2.0),
                intensity: 1.10,
                color: Vec3::new(1.0, 1.0, 1.0),
            };
            let mut s = Scene::new(light);

            s.add(Box::new(crate::objects::Plane::new(
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                plane_mat.clone(),
            )));

            // Sphere
            s.add(Box::new(crate::objects::Sphere::new(
                Vec3::new(-1.2, 0.0, -3.6),
                0.9,
                shiny_green.clone(),
            )));

            // Cube
            s.add(Box::new(crate::objects::Cube::from_center_size(
                Vec3::new(1.4, 0.0, -3.1),
                1.5,
                shiny_red.clone(),
            )));

            // Cylinder
            s.add(Box::new(crate::objects::Cylinder::new(
                Vec3::new(0.0, 0.0, -5.0),
                0.7,
                2.2,
                Arc::new(blue.as_ref().clone().with_reflectivity(if reflect_flag { 0.10 } else { 0.0 })),
            )));

            let cam = Camera::look_at(
                Vec3::new(0.0, 1.4, 2.8),
                Vec3::new(0.0, 0.0, -4.0),
                Vec3::new(0.0, 1.0, 0.0),
                45.0,
                aspect,
            );
            (s, cam)
        }

        // 4) Same as (3) but camera moved (different perspective)
        _ => {
            let light = PointLight {
                pos: Vec3::new(4.0, 6.0, 2.0),
                intensity: 1.10,
                color: Vec3::new(1.0, 1.0, 1.0),
            };
            let mut s = Scene::new(light);

            s.add(Box::new(crate::objects::Plane::new(
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                plane_mat.clone(),
            )));

            s.add(Box::new(crate::objects::Sphere::new(
                Vec3::new(-1.2, 0.0, -3.6),
                0.9,
                shiny_green.clone(),
            )));

            s.add(Box::new(crate::objects::Cube::from_center_size(
                Vec3::new(1.4, 0.0, -3.1),
                1.5,
                shiny_red.clone(),
            )));

            s.add(Box::new(crate::objects::Cylinder::new(
                Vec3::new(0.0, 0.0, -5.0),
                0.7,
                2.2,
                Arc::new(shiny_gray.as_ref().clone().with_reflectivity(if reflect_flag { 0.10 } else { 0.0 })),
            )));

            // Camera moved to the side and slightly higher
            let cam = Camera::look_at(
                Vec3::new(2.8, 2.0, 2.2),
                Vec3::new(0.0, 0.0, -4.0),
                Vec3::new(0.0, 1.0, 0.0),
                45.0,
                aspect,
            );
            (s, cam)
        }
    }
}

pub fn render(scene: &Scene, camera: &Camera, width: u32, height: u32, depth: u32, reflect_enabled: bool) -> Vec<Vec3> {
    let mut pixels = Vec::with_capacity((width * height) as usize);

    // Pixel order must be top-left to top-right, row by row.
    // Our camera uses (u,v) where v=0 is bottom, so we iterate rows top->bottom and map accordingly.
    for j in 0..height {
        let y = (height - 1 - j) as f64; // top row first
        for i in 0..width {
            let u = (i as f64 + 0.5) / (width as f64);
            let v = (y as f64 + 0.5) / (height as f64);
            let r = camera.ray(u, v);
            let col = trace(scene, &r, depth, reflect_enabled);
            pixels.push(col.clamp(0.0, 1.0));
        }
    }

    pixels
}

fn trace(scene: &Scene, r: &Ray, depth: u32, reflect_enabled: bool) -> Vec3 {
    if let Some(rec) = scene.hit(r, EPS, f64::INFINITY) {
        shade(scene, r, &rec, depth, reflect_enabled)
    } else {
        scene.background(r.dir)
    }
}

fn shade(scene: &Scene, r: &Ray, rec: &HitRecord, depth: u32, reflect_enabled: bool) -> Vec3 {
    let mat = &rec.mat;

    let base_color = mat.color_at(rec.p).clamp(0.0, 1.0);

    // Ambient
    let ambient = base_color * mat.ambient;

    // Diffuse + shadows
    let to_light = scene.light.pos - rec.p;
    let dist = to_light.length();
    let ldir = to_light / dist;

    let shadow_origin = rec.p + rec.normal * EPS;
    let shadow_ray = Ray::new(shadow_origin, ldir);

    let in_shadow = scene.hit(&shadow_ray, EPS, dist - EPS).is_some();

    let mut local = ambient;

    if !in_shadow {
        let ndotl = rec.normal.dot(ldir).max(0.0);
        let intensity = mat.diffuse * ndotl * scene.light.intensity;

        let diffuse = base_color
            .hadamard(scene.light.color)
            * intensity;
        
        local += diffuse;
    }

    // Optional reflection (bonus)
    if reflect_enabled && depth > 0 && mat.reflectivity > 0.0 {
        let refl_dir = reflect(r.dir, rec.normal).normalize();
        let refl_ray = Ray::new(rec.p + rec.normal * EPS, refl_dir);
        let refl_col = trace(scene, &refl_ray, depth - 1, reflect_enabled);

        let k = mat.reflectivity.clamp(0.0, 1.0);
        local = local * (1.0 - k) + refl_col * k;
    }

    local
}
