use crate::{
    hittable::{HitRecord, Hittable},
    material::Material,
    ray::Ray,
};
use glam::Vec3;
pub struct Scene {
    objects: Vec<Box<dyn Hittable>>,
}
impl Scene {
    pub fn new() -> Scene {
        Scene {
            objects: Vec::new(),
        }
    }

    pub fn add(&mut self, object: impl Hittable + 'static) {
        self.objects.push(Box::new(object));
    }

    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord<'_>> {
        let mut closest = t_max;
        let mut result = None;

        for object in &self.objects {
            if let Some(hit) = object.hit(ray, t_min, closest) {
                closest = hit.t;
                result = Some(hit);
            }
        }
        result
    }

    pub fn color(&self, ray: &Ray, depth: u32, lights: &[Vec3]) -> Vec3 {
        const EPS: f32 = 0.001;
        const MAX_DEPTH: u32 = 16;
        if depth > MAX_DEPTH {
            return Vec3::ZERO;
        }
        let Some(hit) = self.hit(ray, EPS, f32::INFINITY) else {
            return Vec3::ZERO;
        };
        let (p, n, d) = (hit.point, hit.normal, ray.direction().normalize());
        let Some(m) = hit.material else {
            return n * 0.5 + Vec3::splat(0.5);
        };

        let mut color = m.shade_pixel(&hit, ray, lights, self);
        if m.mirror.max_element() > 0.0 {
            let r = (d - 2.0 * d.dot(n) * n).normalize();
            color += m.mirror * self.color(&Ray::new(p + EPS * r, r), depth + 1, lights);
        }
        if m.transparency.max_element() > 0.0 {
            let entering = hit.front_face;
            let n_f = n;
            let eta = if entering { 1.0 / m.ior } else { m.ior };
            let r = (d - 2.0 * d.dot(n_f) * n_f).normalize();
            let reflected = self.color(&Ray::new(p + EPS * r, r), depth + 1, lights);
            match Material::refract(d, n_f, eta) {
                None => color += m.transparency * reflected,
                Some(t) => {
                    let cos_theta = Material::fresnel_cos(d, t, n_f, entering);
                    let reflectance = Material::sclick(cos_theta, m.ior);
                    color += m.transparency * reflectance * reflected;
                    color += m.transparency
                        * (1.0 - reflectance)
                        * self.color(&Ray::new(p + EPS * t, t), depth + 1, lights);
                }
            }
        }
        color
    }
}
