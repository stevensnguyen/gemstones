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

    fn hit_material( // Finds the closest hit with a specific material
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
        material: &Material,
    ) -> Option<HitRecord<'_>> {
        let mut closest = t_max;
        let mut result = None;

        for object in &self.objects {
            if let Some(hit) = object.hit(ray, t_min, closest) {
                if hit
                    .material
                    .is_some_and(|hit_material| std::ptr::eq(hit_material, material))
                {
                    closest = hit.t;
                    result = Some(hit);
                }
            }
        }
        result
    }
    // Computes the transmittance of light along a ray, accounting for absorption and transparency of materials in the scene.
    pub fn shadow_transmittance(&self, ray: &Ray, max_distance: f32) -> Vec3 {
        const EPS: f32 = 0.001;
        const MAX_HITS: usize = 64;

        let direction = ray.direction().normalize();
        let mut origin = ray.origin();
        let mut remaining = max_distance;
        let mut transmittance = Vec3::ONE;

        for _ in 0..MAX_HITS { // keeps bouncing the ray through transparent materials until it either exits the scene or reaches the maximum number of hits
            if remaining <= EPS {
                return transmittance;
            }

            let shadow_ray = Ray::new(origin, direction); 
            let Some(hit) = self.hit(&shadow_ray, EPS, remaining) else {
                return transmittance;
            };
            let Some(material) = hit.material else {
                return Vec3::ZERO;
            };
            if material.transparency.max_element() <= 0.0 {
                return Vec3::ZERO;
            }

            if hit.front_face {
                let inside_ray = Ray::new(hit.point + EPS * direction, direction);
                let exit_hit = self.hit_material(&inside_ray, EPS, f32::INFINITY, material);
                transmittance *= material.transparency;

                if let Some(exit_hit) = exit_hit {
                    let inside_distance = (exit_hit.point - hit.point).length();
                    let distance_to_exit = hit.t + inside_distance;
                    if distance_to_exit >= remaining {
                        return transmittance
                            * material.beer_lambert((remaining - hit.t).max(0.0));
                    }

                    transmittance *= material.beer_lambert(inside_distance);
                    remaining -= distance_to_exit + EPS;
                    origin = exit_hit.point + EPS * direction;
                } else {
                    remaining -= hit.t + EPS;
                    origin = hit.point + EPS * direction;
                }
            } else {
                transmittance *= material.beer_lambert(hit.t);
                remaining -= hit.t + EPS;
                origin = hit.point + EPS * direction;
            }
        }

        Vec3::ZERO
    }
    // Computes the color seen along a ray, accounting for lighting, reflections, and refractions in the scene.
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
            let r = (d - 2.0 * d.dot(n_f) * n_f).normalize();
            if m.dispersion > 0.0 {
                let iors = m.ior_rgb();
                for channel in 0..3 {
                    let ior = iors[channel];
                    let eta = if entering { 1.0 / ior } else { ior };
                    let reflected = self.color_channel(
                        &Ray::new(p + EPS * r, r),
                        depth + 1,
                        lights,
                        channel,
                    );
                    match Material::refract(d, n_f, eta) {
                        None => color[channel] += m.transparency[channel] * reflected,
                        Some(t) => {
                            let cos_theta = Material::fresnel_cos(d, n_f);
                            let reflectance = Material::sclick(cos_theta, ior);
                            color[channel] +=
                                m.transparency[channel] * reflectance * reflected;
                            let refracted_ray = Ray::new(p + EPS * t, t);
                            let attenuation = if entering {
                                self.hit_material(&refracted_ray, EPS, f32::INFINITY, m)
                                    .map(|exit_hit| {
                                        m.beer_lambert((exit_hit.point - p).length())[channel]
                                    })
                                    .unwrap_or(1.0)
                            } else {
                                1.0
                            };
                            let transmitted = self.color_channel(
                                &refracted_ray,
                                depth + 1,
                                lights,
                                channel,
                            );
                            color[channel] += m.transparency[channel]
                                * (1.0 - reflectance)
                                * attenuation
                                * transmitted;
                        }
                    }
                }
            } else { // no dispersion 
                let eta = if entering { 1.0 / m.ior } else { m.ior };
                let reflected = self.color(&Ray::new(p + EPS * r, r), depth + 1, lights);
                match Material::refract(d, n_f, eta) {
                    None => color += m.transparency * reflected,
                    Some(t) => {
                        let cos_theta = Material::fresnel_cos(d, n_f);
                        let reflectance = Material::sclick(cos_theta, m.ior);
                        color += m.transparency * reflectance * reflected;
                        let refracted_ray = Ray::new(p + EPS * t, t);
                        let attenuation = if entering {
                            self.hit_material(&refracted_ray, EPS, f32::INFINITY, m)
                                .map(|exit_hit| m.beer_lambert((exit_hit.point - p).length()))
                                .unwrap_or(Vec3::ONE)
                        } else { // exiting the material, no further absorption
                            Vec3::ONE
                        };
                        color += m.transparency
                            * (1.0 - reflectance)
                            * attenuation
                            * self.color(&refracted_ray, depth + 1, lights);
                    }
                }
            }
        }
        color
    }

    fn color_channel(
        &self,
        ray: &Ray,
        depth: u32,
        lights: &[Vec3],
        channel: usize,
    ) -> f32 {
        const EPS: f32 = 0.001;
        const MAX_DEPTH: u32 = 16;
        if depth > MAX_DEPTH {
            return 0.0;
        }
        let Some(hit) = self.hit(ray, EPS, f32::INFINITY) else {
            return 0.0;
        };
        let (p, n, d) = (hit.point, hit.normal, ray.direction().normalize());
        let Some(m) = hit.material else {
            return (n * 0.5 + Vec3::splat(0.5))[channel];
        };

        let mut color = m.shade_pixel(&hit, ray, lights, self)[channel];
        if m.mirror.max_element() > 0.0 {
            let reflected = (d - 2.0 * d.dot(n) * n).normalize();
            color += m.mirror[channel]
                * self.color_channel(
                    &Ray::new(p + EPS * reflected, reflected),
                    depth + 1,
                    lights,
                    channel,
                );
        }
        if m.transparency.max_element() > 0.0 {
            let entering = hit.front_face;
            let ior = m.ior_rgb()[channel];
            let eta = if entering { 1.0 / ior } else { ior };
            let reflected = (d - 2.0 * d.dot(n) * n).normalize();
            let reflected_color = self.color_channel(
                &Ray::new(p + EPS * reflected, reflected),
                depth + 1,
                lights,
                channel,
            );
            match Material::refract(d, n, eta) {
                None => color += m.transparency[channel] * reflected_color,
                Some(t) => {
                    let cos_theta = Material::fresnel_cos(d, n);
                    let reflectance = Material::sclick(cos_theta, ior);
                    color += m.transparency[channel] * reflectance * reflected_color;
                    let refracted_ray = Ray::new(p + EPS * t, t);
                    let attenuation = if entering {
                        self.hit_material(&refracted_ray, EPS, f32::INFINITY, m)
                            .map(|exit_hit| {
                                m.beer_lambert((exit_hit.point - p).length())[channel]
                            })
                            .unwrap_or(1.0)
                    } else {
                        1.0
                    };
                    color += m.transparency[channel]
                        * (1.0 - reflectance)
                        * attenuation
                        * self.color_channel(&refracted_ray, depth + 1, lights, channel);
                }
            }
        }
        color
    }
}
