use crate::{material::Material, ray::Ray, vec3::Vec3};
use std::sync::Arc;

pub const EPS: f64 = 1e-4;

#[derive(Clone)]
pub struct HitRecord {
    pub t: f64,
    pub p: Vec3,
    pub normal: Vec3, // oriented to oppose the incoming ray
    pub mat: Arc<Material>,
}

pub trait Hittable: Send + Sync {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
}

// ---------------- Sphere ----------------

pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
    pub mat: Arc<Material>,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f64, mat: Arc<Material>) -> Self {
        Self {
            center,
            radius: radius.max(1e-8),
            mat,
        }
    }
}

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        // (o + td - c)^2 = R^2 -> quadratic
        let oc = r.origin - self.center;
        let a = r.dir.dot(r.dir);
        let half_b = oc.dot(r.dir);
        let c = oc.dot(oc) - self.radius * self.radius;

        let disc = half_b * half_b - a * c;
        if disc < 0.0 {
            return None;
        }
        let sqrtd = disc.sqrt();

        // nearest root
        let mut t = (-half_b - sqrtd) / a;
        if t < t_min || t > t_max {
            t = (-half_b + sqrtd) / a;
            if t < t_min || t > t_max {
                return None;
            }
        }

        let p = r.at(t);
        let outward = (p - self.center) / self.radius;
        let normal = orient_normal(outward, r.dir);

        Some(HitRecord {
            t,
            p,
            normal,
            mat: self.mat.clone(),
        })
    }
}

// ---------------- Plane (infinite) ----------------
// Plane defined by point P0 and normal N (normalized)

pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub mat: Arc<Material>,
}

impl Plane {
    pub fn new(point: Vec3, normal: Vec3, mat: Arc<Material>) -> Self {
        Self {
            point,
            normal: normal.normalize(),
            mat,
        }
    }
}

impl Hittable for Plane {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denom = self.normal.dot(r.dir);
        if denom.abs() < 1e-10 {
            return None; // parallel
        }
        let t = (self.point - r.origin).dot(self.normal) / denom;
        if t < t_min || t > t_max {
            return None;
        }

        let p = r.at(t);
        let outward = self.normal;
        let normal = orient_normal(outward, r.dir);

        Some(HitRecord {
            t,
            p,
            normal,
            mat: self.mat.clone(),
        })
    }
}

// ---------------- Cube (Axis-Aligned) ----------------
// AABB slab intersection.

pub struct Cube {
    pub min: Vec3,
    pub max: Vec3,
    pub mat: Arc<Material>,
}

impl Cube {
    pub fn from_center_size(center: Vec3, size: f64, mat: Arc<Material>) -> Self {
        let h = (size.abs() * 0.5).max(1e-8);
        Self {
            min: Vec3::new(center.x - h, center.y - h, center.z - h),
            max: Vec3::new(center.x + h, center.y + h, center.z + h),
            mat,
        }
    }
}

impl Hittable for Cube {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        // Track entering t and corresponding outward normal.
        let mut t_enter = t_min;
        let mut t_exit = t_max;
        let mut enter_normal = Vec3::new(0.0, 0.0, 0.0);

        // X
        if !slab(
            r.origin.x,
            r.dir.x,
            self.min.x,
            self.max.x,
            &mut t_enter,
            &mut t_exit,
            &mut enter_normal,
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ) {
            return None;
        }
        // Y
        if !slab(
            r.origin.y,
            r.dir.y,
            self.min.y,
            self.max.y,
            &mut t_enter,
            &mut t_exit,
            &mut enter_normal,
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ) {
            return None;
        }
        // Z
        if !slab(
            r.origin.z,
            r.dir.z,
            self.min.z,
            self.max.z,
            &mut t_enter,
            &mut t_exit,
            &mut enter_normal,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
        ) {
            return None;
        }

        if t_enter > t_exit {
            return None;
        }

        let t = t_enter;
        if t < t_min || t > t_max {
            return None;
        }

        let p = r.at(t);
        let normal = orient_normal(enter_normal, r.dir);

        Some(HitRecord {
            t,
            p,
            normal,
            mat: self.mat.clone(),
        })
    }
}

fn slab(
    o: f64,
    d: f64,
    minv: f64,
    maxv: f64,
    t_enter: &mut f64,
    t_exit: &mut f64,
    enter_normal: &mut Vec3,
    normal_min_face: Vec3,
    normal_max_face: Vec3,
) -> bool {
    if d.abs() < 1e-12 {
        // Ray parallel to slab: must be within bounds
        return o >= minv && o <= maxv;
    }
    let inv_d = 1.0 / d;

    // For a given axis: entering plane depends on ray direction sign.
    let (t0, n0, t1, _n1) = if inv_d >= 0.0 {
        ((minv - o) * inv_d, normal_min_face, (maxv - o) * inv_d, normal_max_face)
    } else {
        ((maxv - o) * inv_d, normal_max_face, (minv - o) * inv_d, normal_min_face)
    };

    // Expand overall interval
    if t0 > *t_enter {
        *t_enter = t0;
        *enter_normal = n0;
    }
    *t_exit = t1.min(*t_exit);

    *t_enter <= *t_exit
}

// ---------------- Cylinder (finite, y-axis, with caps) ----------------
// Cylinder centered at `center`, axis = Y, radius r, height h.
// Side: x^2 + z^2 = r^2 with y within [ymin, ymax]
// Caps: disks at y=ymin and y=ymax

pub struct Cylinder {
    pub center: Vec3,
    pub radius: f64,
    pub height: f64,
    pub mat: Arc<Material>,
}

impl Cylinder {
    pub fn new(center: Vec3, radius: f64, height: f64, mat: Arc<Material>) -> Self {
        Self {
            center,
            radius: radius.max(1e-8),
            height: height.max(1e-8),
            mat,
        }
    }
}

impl Hittable for Cylinder {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let oc = r.origin - self.center;
        let ymin = -self.height * 0.5;
        let ymax = self.height * 0.5;

        // Side intersection: solve (ox + t dx)^2 + (oz + t dz)^2 = r^2
        let a = r.dir.x * r.dir.x + r.dir.z * r.dir.z;
        let b = 2.0 * (oc.x * r.dir.x + oc.z * r.dir.z);
        let c = oc.x * oc.x + oc.z * oc.z - self.radius * self.radius;

        let mut best: Option<HitRecord> = None;

        if a.abs() > 1e-12 {
            let disc = b * b - 4.0 * a * c;
            if disc >= 0.0 {
                let sq = disc.sqrt();
                let mut t0 = (-b - sq) / (2.0 * a);
                let mut t1 = (-b + sq) / (2.0 * a);
                if t0 > t1 {
                    std::mem::swap(&mut t0, &mut t1);
                }

                // pick nearest valid root within height bounds
                for t in [t0, t1] {
                    if t < t_min || t > t_max {
                        continue;
                    }
                    let p = r.at(t) - self.center;
                    if p.y < ymin || p.y > ymax {
                        continue;
                    }
                    let outward = Vec3::new(p.x, 0.0, p.z).normalize();
                    let normal = orient_normal(outward, r.dir);
                    best = Some(HitRecord {
                        t,
                        p: p + self.center,
                        normal,
                        mat: self.mat.clone(),
                    });
                    break;
                }
            }
        }

        // Caps
        // y = ymin: plane normal (0,-1,0)
        // y = ymax: plane normal (0, 1,0)
        for (ycap, outward_n) in [(ymin, Vec3::new(0.0, -1.0, 0.0)), (ymax, Vec3::new(0.0, 1.0, 0.0))] {
            if r.dir.y.abs() < 1e-12 {
                continue;
            }
            let t = (self.center.y + ycap - r.origin.y) / r.dir.y;
            if t < t_min || t > t_max {
                continue;
            }
            let p = r.at(t) - self.center;
            let dist2 = p.x * p.x + p.z * p.z;
            if dist2 <= self.radius * self.radius {
                let normal = orient_normal(outward_n, r.dir);
                let rec = HitRecord {
                    t,
                    p: p + self.center,
                    normal,
                    mat: self.mat.clone(),
                };
                best = match best {
                    None => Some(rec),
                    Some(prev) => {
                        if t < prev.t { Some(rec) } else { Some(prev) }
                    }
                };
            }
        }

        best
    }
}

// ---------------- helpers ----------------

fn orient_normal(outward: Vec3, ray_dir: Vec3) -> Vec3 {
    // Ensure the normal faces against the ray direction to avoid “inside-out” shading artifacts.
    if outward.dot(ray_dir) > 0.0 {
        -outward
    } else {
        outward
    }
}
