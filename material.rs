use crate::{hittable::HitRecord, ray::Ray, scene::Scene};
use glam::{Vec2, Vec3};
use image::RgbImage;

pub struct Material {
    pub diffuse: Vec3,
    pub specular: f32,
    pub shininess: f32,
    pub emission: Vec3,
    diffuse_texture: Option<RgbImage>,
}

impl Material {
    pub fn new(diffuse: Vec3, specular: f32, shininess: f32) -> Material {
        Self {
            diffuse,
            specular,
            shininess,
            emission: Vec3::ZERO,
            diffuse_texture: None,
        }
    }

    pub fn with_diffuse_texture(mut self, texture: RgbImage) -> Self {
        self.diffuse_texture = Some(texture);
        self
    }

    fn diffuse_at(&self, uv: Option<Vec2>) -> Vec3 {
        match (&self.diffuse_texture, uv) {
            (Some(texture), Some(uv)) => {
                let u = uv.x.rem_euclid(1.0);
                let v = uv.y.clamp(0.0, 1.0);
                let x = ((u * texture.width() as f32) as u32).min(texture.width() - 1);
                let y = ((v * texture.height() as f32) as u32).min(texture.height() - 1);
                let pixel = texture.get_pixel(x, y);
                Vec3::new(
                    pixel[0] as f32 / 255.0,
                    pixel[1] as f32 / 255.0,
                    pixel[2] as f32 / 255.0,
                )
            }
            _ => self.diffuse,
        }
    }

    pub fn shade_pixel(  
        &self,
        hit: &HitRecord<'_>,
        viewing_ray: &Ray,
        lights: &[Vec3],
        scene: &Scene,
    ) -> Vec3 {
        let albedo = self.diffuse_at(hit.uv); // pixel used as the diffuse color for shading
        let ambient = albedo * 0.1; // L = k subscript a * I subscript a
        let mut visible = Vec3::ZERO;
        for light in lights {
            // adds up all the lights, provided there's more than one
            let p = hit.point; // point p
            let n = hit.normal; // unit normal n
            let k = albedo; // material k subscript d
            let v = -viewing_ray.direction().normalize(); // unit vector from p toward the eye
            let l = (light - p).normalize(); // unit vector l from p toward the light
            let to_light = light - p; // vector from p to light
            let t_light = (light - p).length(); // distance to light
            let shadow_ray = Ray::new(p, to_light / t_light);
            let in_shadow = scene.hit(&shadow_ray, 0.001, t_light).is_some(); // bool, not a hit, epsilon is .001
            let h = (v + l).normalize_or_zero(); // half vector between l and v
            let clamp_nl = n.dot(l).max(0.0); // clamps max(0, n dot l)
            let diffuse = k * 1.0 * clamp_nl; // k subscript d * I * max(0, n dot l);;
            let clamp_nh = n.dot(h).max(0.0); // clamps max(0, n dot h)
            let specular = self.specular * 1.0 * clamp_nh.powf(self.shininess); // k subscript s * I * max(0, n dot h)^shininess
            if !in_shadow {
                visible += diffuse + specular
            }; // shadow test, skips if in_shadow is true
            let color = ambient + visible; // L = ambient + diffuse + specular or ambient + 0 if in shadow
        }
        (ambient + visible + self.emission).clamp(Vec3::ZERO, Vec3::ONE)
    }
}
