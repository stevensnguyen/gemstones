use crate::ray::Ray;
use glam::{Vec3, vec3};
pub struct Camera {
    origin: Vec3,     // eye position in world space
    lower_left: Vec3, // lower-left corner in world space
    horizontal: Vec3, // horizontal vector
    vertical: Vec3,   // vertical vector
}

impl Camera {
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, vfov_deg: f32, aspect: f32) -> Self {
        let theta = vfov_deg.to_radians();
        let h = (theta * 0.5).tan();
        let viewport_h = 2.0 * h;
        let viewport_w = aspect * viewport_h;

        let w = (eye - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        let horizontal = viewport_w * u;
        let vertical = viewport_h * v;
        let lower_left = eye - horizontal * 0.5 - vertical * 0.5 - w;

        Self {
            origin: eye,
            lower_left,
            horizontal,
            vertical,
        }
    }

    pub fn ray(&self, s: f32, t: f32) -> Ray {
        // point on the viewport this pixel looks through
        let p = self.lower_left + s * self.horizontal + t * self.vertical;

        // perspective: every ray leaves the eye
        Ray::new(self.origin, p - self.origin)
        //         origin    direction (not normalized)
    }
}

mod tests {
    use super::*;

    #[test]
    fn rays_through_all_viewplane_corners_match_expected_directions() {
        let camera = Camera::new(Vec3::ZERO, vec3(0.0, 0.0, -1.0), Vec3::Y, 90.0, 2.0);
        let corners = [
            (0.0, 0.0, vec3(-2.0, -1.0, -1.0)),
            (1.0, 0.0, vec3(2.0, -1.0, -1.0)),
            (0.0, 1.0, vec3(-2.0, 1.0, -1.0)),
            (1.0, 1.0, vec3(2.0, 1.0, -1.0)),
        ];

        for (s, t, expected_direction) in corners {
            let ray = camera.ray(s, t);
            assert_eq!(ray.origin(), Vec3::ZERO);
            assert!(
                (ray.direction() - expected_direction).abs().max_element() < 1e-5,
                "ray at ({s}, {t}) had direction {:?}, expected {:?}",
                ray.direction(),
                expected_direction,
            );
        }
    }
}
