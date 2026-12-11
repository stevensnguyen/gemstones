use crate::{hittable::HitRecord, ray::Ray, scene::Scene};
use glam::{Vec2, Vec3};
use image::RgbImage;

pub struct Material {
    pub diffuse: Vec3, // diffuse color (0 = black, 1 = white)
    pub specular: f32, // specular coefficient (0 = not shiny, 1 = very shiny)
    pub shininess: f32, // phong exponent (higher = smaller specular highlight)
    pub emission: Vec3, // emission color (0 = no emission, 1 = full emission)
    pub mirror: Vec3, // mirror coefficient (0 = not a mirror)
    pub transparency: Vec3,  // transparency (0 = opaque)
    pub ior: f32, // index of refraction (1.0 = air)
    pub dispersion: f32,
    pub absorption: Vec3, // natural-log absorption coefficient per scene unit
    diffuse_texture: Option<RgbImage>,
}

pub const GEMSTONE_EMERALD: Material = Material {
    diffuse: Vec3::new(0.025, 0.12, 0.035),
    specular: 0.9,
    shininess: 100.0,
    emission: Vec3::ZERO,
    mirror: Vec3::ZERO,
    transparency: Vec3::splat(0.9),
    ior: 1.57,
    dispersion: 0.0,
    absorption: Vec3::new(1.3863, 0.2231, 0.6931), // Example T=(0.25, 0.8, 0.5) over one scene unit
    diffuse_texture: None,
};

pub const GEMSTONE_DIAMOND: Material = Material {
    diffuse: Vec3::new(0.015, 0.04, 0.14),
    specular: 1.0,
    shininess: 200.0,
    emission: Vec3::ZERO,
    mirror: Vec3::ZERO,
    transparency: Vec3::new(0.9, 0.9, 0.9),
    ior: 2.42,
    dispersion: 0.02,
    absorption: Vec3::new(1.2, 0.45, 0.06),
    diffuse_texture: None,
};

pub const GEMSTONE_CARBOCHON: Material = Material {
    diffuse: Vec3::new(0.08, 0.015, 0.12),
    specular: 0.5,
    shininess: 10.0,
    emission: Vec3::ZERO,
    mirror: Vec3::ZERO,
    transparency: Vec3::splat(0.9),
    ior: 1.66,
    dispersion: 0.0,
    absorption: Vec3::new(0.25, 1.5, 0.12),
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
            dispersion: 0.0,
            absorption: Vec3::ZERO,
            diffuse_texture: None,
        }
    }

    pub fn beer_lambert(&self, distance: f32) -> Vec3 { // returns the transmittance of light through a material over a given distance, using the Beer-Lambert law      
        Vec3::new(
            (-self.absorption.x * distance).exp(),
            (-self.absorption.y * distance).exp(),
            (-self.absorption.z * distance).exp(),
        )
    }
    
    pub fn ior_rgb(&self) -> Vec3 { // returns the index of refraction for red, green, and blue light, accounting for dispersion
        Vec3::new(self.ior - self.dispersion, self.ior, self.ior + self.dispersion)
    }

    pub fn refract(d: Vec3, n: Vec3, eta: f32) -> Option<Vec3> { // returns the refracted ray direction, or None if total internal reflection occurs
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

    pub fn fresnel_cos(d: Vec3, n_f: Vec3) -> f32 {
        -d.dot(n_f)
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

            let t_light = (light - p).length(); // distance to light
            let shadow_ray = Ray::new(p + 0.001 * l, l);
            let shadow_transmittance =
                scene.shadow_transmittance(&shadow_ray, (t_light - 0.001).max(0.0));
            let h = (v + l).normalize_or_zero(); // half vector between l and v
            let clamp_nl = n.dot(l).max(0.0); // clamps max(0, n dot l)
            let sample_weight = 1.0 / lights.len() as f32;
            let diffuse = k * 0.95 * sample_weight * clamp_nl; // k subscript d * I * max(0, n dot l);;
            let clamp_nh = n.dot(h).max(0.0); // clamps max(0, n dot h)
            let specular =
                self.specular * 0.95 * sample_weight * clamp_nh.powf(self.shininess); // k subscript s * I * max(0, n dot h)^shininess
            visible += shadow_transmittance * (diffuse + Vec3::splat(specular));
            let color = ambient + visible; // L = ambient + diffuse + specular or ambient + 0 if in shadow
        }
        (ambient + visible + self.emission).clamp(Vec3::ZERO, Vec3::ONE)
    }
}


