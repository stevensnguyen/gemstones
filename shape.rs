use crate::{
    hittable::{HitRecord, Hittable},
    material::Material,
    plane::Plane,
    ray::Ray,
    sphere::Sphere,
};
use glam::{Mat3, Mat4, Vec3};

pub enum Geometry {
    Sphere(Sphere),
    Plane(Plane),
}

pub struct Shape {
    pub geometry: Geometry,
    translation: Vec3,
    rotation: Vec3,
    scale: Vec3,
}

impl Shape {
    pub fn new(geometry: Geometry, translation: Vec3, rotation: Vec3, scale: Vec3) -> Self {
        Self {
            geometry,
            translation,
            rotation,
            scale,
        }
    }

    pub fn sphere(center: Vec3, radius: f32, material: Material) -> Self {
        //
        Self::new(
            Geometry::Sphere(Sphere::new(Vec3::ZERO, radius, material)),
            center,
            Vec3::ZERO,
            Vec3::ONE,
        )
    }

    pub fn plane(offset: f32, normal: Vec3, material: Material) -> Self {
        Self::new(
            Geometry::Plane(Plane::new(offset, normal, material)),
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ONE,
        )
    }

    pub fn transform(&self) -> Mat4 {
        let translation_matrix = Mat4::from_translation(self.translation);
        let rotation_matrix = Mat4::from_rotation_x(self.rotation.x)
            * Mat4::from_rotation_y(self.rotation.y)
            * Mat4::from_rotation_z(self.rotation.z);
        let scale_matrix = Mat4::from_scale(self.scale);
        translation_matrix * rotation_matrix * scale_matrix
    }
}

impl Hittable for Shape {
    fn hit<'a>(&'a self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord<'a>> {
        if self.scale.abs().min_element() <= f32::EPSILON {
            return None;
        }

        let transform = self.transform();
        let inverse_transform = transform.inverse();
        let local_ray = ray.transform(inverse_transform);
        let local_hit = match &self.geometry {
            Geometry::Sphere(sphere) => sphere.hit(&local_ray, t_min, t_max)?,
            Geometry::Plane(plane) => plane.hit(&local_ray, t_min, t_max)?,
        };

        let point = transform.transform_point3(local_hit.point);
        let normal_matrix = Mat3::from_mat4(inverse_transform).transpose();
        let normal = (normal_matrix * local_hit.normal).normalize();

        Some(HitRecord::new(
            ray,
            local_hit.t,
            point,
            normal,
            local_hit.material,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translated_sphere_hit_is_reported_in_world_space() {
        let material = Material::new(Vec3::ONE, 0.0, 16.0);
        let shape = Shape::sphere(Vec3::new(0.0, 0.0, -5.0), 1.0, material);
        let ray = Ray::new(Vec3::ZERO, -Vec3::Z);

        let hit = shape.hit(&ray, 0.001, f32::INFINITY).unwrap();

        assert_eq!(hit.t, 4.0);
        assert_eq!(hit.point, Vec3::new(0.0, 0.0, -4.0));
        assert_eq!(hit.normal, Vec3::Z);
    }
}
