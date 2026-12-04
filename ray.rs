use glam::*;
use std::fmt;

pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

impl Ray {
    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    pub fn new(origin: Vec3, direction: Vec3) -> Ray {
        Ray { origin, direction }
    }

    pub fn evaluate(&self, t: f32) -> Vec3 {
        self.origin + t * self.direction
    }

    pub fn transform(&self, matrix: Mat4) -> Ray {
        let origin = matrix.transform_point3(self.origin);
        let direction = matrix.transform_vector3(self.direction);
        Ray::new(origin, direction)
    }
}

impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "origin: {}, direction: {}", self.origin, self.direction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_ray() {
        let ray: Ray = Ray::new(vec3(1.0, 2.0, 3.0), vec3(1.0, 0.0, 0.0));
        assert_eq!(ray.origin(), vec3(1.0, 2.0, 3.0));
        assert_eq!(ray.direction(), vec3(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_evaluate() {
        let ray = Ray::new(vec3(1.0, 1.0, 1.0), vec3(1.0, 0.0, 0.0));
        let point = ray.evaluate(2.0);
        assert_eq!(point, vec3(3.0, 1.0, 1.0));
    }

    #[test]
    fn check_direction() {
        let ray = Ray::new(vec3(1.0, 1.0, 1.0), vec3(1.0, 0.0, 0.0));
        assert_eq!(ray.direction(), vec3(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_transform() {
        let ray = Ray::new(vec3(1.0, 1.0, 1.0), vec3(1.0, 0.0, 0.0));
        let matrix = Mat4::from_translation(vec3(1.0, 0.0, 0.0));
        let transformed = ray.transform(matrix);
        assert_eq!(transformed.origin(), vec3(2.0, 1.0, 1.0));
        assert_eq!(transformed.direction(), vec3(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_display() {
        let ray = Ray::new(vec3(1.0, 1.0, 1.0), vec3(1.0, 0.0, 0.0));
        let display = format!("{}", ray);
        assert_eq!(display, "origin: [1, 1, 1], direction: [1, 0, 0]");
    }
}
