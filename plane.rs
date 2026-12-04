use crate::{
    hittable::{HitRecord, Hittable},
    material::Material,
    ray::Ray,
};
use glam::Vec3;

pub struct Plane {
    pub a: f32,
    pub n: Vec3,
    pub material: Material,
}

impl Plane {
    pub fn new(a: f32, n: Vec3, material: Material) -> Plane {
        Plane { a, n, material }
    }
}

impl Hittable for Plane {
    fn hit<'a>(&'a self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord<'a>> {
        let denom = ray.direction().dot(self.n);
        if denom.abs() < 1e-6 {
            return None;
        }

        let t = (self.a - ray.origin().dot(self.n)) / denom;
        if t < t_min || t > t_max {
            return None;
        }

        let p = ray.evaluate(t);
        let n = self.n.normalize();
        Some(HitRecord::new(ray, t, p, n, Some(&self.material)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_returns_correct_intersection_point() {
        let plane = Plane::new(0.0, Vec3::Y, Material::new(Vec3::ONE, 0.0, 16.0));
        let ray = Ray::new(Vec3::Y, -Vec3::Y);

        let hit = plane.hit(&ray, 0.001, f32::INFINITY).unwrap();

        assert_eq!(hit.t, 1.0);
        assert_eq!(hit.point, Vec3::ZERO);
        assert_eq!(hit.normal, Vec3::Y);
    }
}
