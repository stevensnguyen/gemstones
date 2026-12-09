use crate::{hittable::HitRecord, ray::Ray, scene::Scene};
use glam::{Vec2, Vec3};
use image::RgbImage;

pub struct Material {
    pub diffuse: Vec3,
    pub specular: f32,
    pub shininess: f32,
    pub emission: Vec3,
    pub mirror: Vec3, // mirror coefficient (0 = not a mirror)
    pub transparency: Vec3,  // transparency (0 = opaque)
    pub ior: f32, // index of refraction (1.0 = air)
    diffuse_texture: Option<RgbImage>,
}

pub const GEMSTONE_EMERALD: Material = Material {
    diffuse: Vec3::new(0.075, 0.612, 0.075),
    specular: 0.9,
    shininess: 100.0,
    emission: Vec3::ZERO,
    mirror: Vec3::ZERO,
    transparency: Vec3::new(0.1, 0.1, 0.1),
    ior: 1.57,
    diffuse_texture: None,
};

pub const GEMSTONE_DIAMOND: Material = Material {
    diffuse: Vec3::new(0.8, 0.8, 0.8),
    specular: 1.0,
    shininess: 200.0,
    emission: Vec3::ZERO,
    mirror: Vec3::ZERO,
    transparency: Vec3::new(0.9, 0.9, 0.9),
    ior: 2.42,
    diffuse_texture: None,
};

pub const GEMSTONE_CARBOCHON: Material = Material {
    diffuse: Vec3::new(0.8, 0.8, 0.8),
    specular: 0.5,
    shininess: 10.0,
    emission: Vec3::ZERO,
    mirror: Vec3::ZERO,
    transparency: Vec3::new(0.1, 0.1, 0.1),
    ior: 1.66,
    diffuse_texture: None,
};


impl Material {
    pub fn new(diffuse: Vec3, specular: f32, shininess: f32) -> Material {
        Self {
            diffuse,
            specular,
            shininess,
            emission: Vec3::ZERO,
            mirror: Vec3::ZERO,
            transparency: Vec3::ZERO,
            ior: 1.0,
            diffuse_texture: None,
        }
    }

    pub fn refract(d: Vec3, n: Vec3, eta: f32) -> Option<Vec3> {
        let cos_theta = -d.dot(n);
        let k = 1.0 - eta * eta * (1.0 - cos_theta * cos_theta);
        if k < 0.0 {
            return None; // sin(phi) > 1
        }
        let tangent = eta * (d + cos_theta * n); // scaled tangent part
        Some(tangent - k.sqrt() * n)
    }

    pub fn sclick(cos_theta: f32, n_t: f32) -> f32 {
        let r0 = ((n_t - 1.0) / (n_t + 1.0)).powi(2);
        r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
    }

    pub fn fresnel_cos(d: Vec3, t: Vec3, n_f: Vec3, entering: bool) -> f32 {
        if entering { -d.dot(n_f) } else { -t.dot(n_f) }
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
