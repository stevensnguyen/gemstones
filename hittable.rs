use crate::{material::Material, ray::Ray};
use glam::{Vec2, Vec3};
pub struct MeshHit {
    pub triangle: usize,
    pub beta: f32,
    pub gamma: f32,
}
pub struct HitRecord<'a> {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub front_face: bool,
    pub uv: Option<Vec2>,
    pub material: Option<&'a Material>,
    pub mesh: Option<MeshHit>,
}

impl<'a> HitRecord<'a> {
    pub fn with_uv(mut self, uv: Vec2) -> Self {
        self.uv = Some(uv);
        self
    }

    pub fn mesh_hit(mut self, triangle: usize, beta: f32, gamma: f32) -> Self {
        self.mesh = Some(MeshHit {
            triangle,
            beta,
            gamma,
        });
        self
    }
    pub fn new(
        ray: &Ray,
        t: f32,
        point: Vec3,
        outward_normal: Vec3,
        material: Option<&'a Material>,
    ) -> Self {
        let front_face = ray.direction().dot(outward_normal) < 0.0;
        let normal = if front_face {
            outward_normal
        } else {
            -outward_normal
        };

        Self {
            t,
            point,
            normal,
            front_face,
            uv: None,
            material,
            mesh: None,
        }
    }
}

pub trait Hittable {
    fn hit<'a>(&'a self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord<'a>>;
}
