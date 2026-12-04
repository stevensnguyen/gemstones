use crate::{
    hittable::{HitRecord, Hittable},
    material::Material,
    ray::Ray,
};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub struct Sphere {
    pub c: Vec3,
    pub r: f32,
    pub material: Material,
}

impl Sphere {
    pub fn new(c: Vec3, r: f32, material: Material) -> Sphere {
        Sphere { c, r, material }
    }

    fn spherical_uv(n: Vec3) -> Vec2 {  // converts a unit normal into (u,v) coordinates using spherical coordinates
        let phi = (-n.z).atan2(n.x).rem_euclid(TAU);
        let theta = n.y.clamp(-1.0, 1.0).acos();
        Vec2::new(phi / TAU, theta / PI)
    }

    fn uv_at(&self, point: Vec3) -> Vec2 {  // takes a point on the sphere, converts it to a unit normal, and then converts that to spherical coordinates (u, v)
        Self::spherical_uv((point - self.c) / self.r)
    }
}

impl Hittable for Sphere {
    fn hit<'a>(&'a self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord<'a>> {
        let e = ray.origin();
        let d = ray.direction();
        let ec = e - self.c;
        let a = d.dot(d);
        let b = 2.0 * d.dot(ec);
        let c = ec.dot(ec) - self.r * self.r;
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {
            return None;
        }
        let sq = disc.sqrt();

        let mut t = (-b - sq) / (2.0 * a);
        if t < t_min || t > t_max {
            t = (-b + sq) / (2.0 * a);
            if t < t_min || t > t_max {
                return None;
            }
        }
        let p = e + t * d;
        let n = (p - self.c) / self.r;
        Some(HitRecord::new(ray, t, p, n, Some(&self.material)).with_uv(self.uv_at(p)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_returns_correct_intersection_point() {
        let sphere = Sphere {
            c: Vec3::ZERO,
            r: 1.0,
            material: Material::new(Vec3::ONE, 0.0, 16.0),
        };
        let ray = Ray::new(Vec3::new(0.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0));

        let hit = sphere
            .hit(&ray, 0.001, f32::INFINITY)
            .expect("ray should intersect the sphere");

        assert_eq!(hit.t, 2.0);
        assert_eq!(hit.point, Vec3::new(0.0, 0.0, -1.0));
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, -1.0));
        assert!(hit.uv.unwrap().distance(Vec2::new(0.25, 0.5)) < 1e-6);
    }

    #[test]
    fn uv_uses_outward_normal_for_inside_hit() {
        let sphere = Sphere {
            c: Vec3::ZERO,
            r: 1.0,
            material: Material::new(Vec3::ONE, 0.0, 16.0),
        };
        let ray = Ray::new(Vec3::ZERO, Vec3::X);

        let hit = sphere
            .hit(&ray, 0.001, f32::INFINITY)
            .expect("ray should intersect the sphere");

        assert_eq!(hit.normal, Vec3::NEG_X);
        assert!(hit.uv.unwrap().distance(Vec2::new(0.0, 0.5)) < 1e-6);
    }
}
