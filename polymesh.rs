use glam::{Vec2, Vec3};
use crate::{
    hittable::{HitRecord, Hittable},
    ray::Ray,
    material::Material
};
pub struct PolyMesh {
    vertices: Vec<Vec3>,      // vertex table: one point per vertex
    triangles: Vec<[u32; 3]>, // index table: three vertex indices per face
    normals: Vec<Vec3>,       // optional: one per vertex (same length as vertices)
    material: Option<Material>,
    bounds: Option<(Vec3, Vec3)>,
}

impl Default for PolyMesh { //
    fn default() -> Self {
        Self {
            vertices: Vec::new(),
            triangles: Vec::new(),
            normals: Vec::new(),
            material: None,
            bounds: None,
        }
    }
}

impl PolyMesh {
    pub fn set_material(&mut self, material: Material) {
        self.material = Some(material);
    }

    pub fn new(vertices: Vec<Vec3>, triangles: Vec<[u32; 3]>) -> Self {
        let bounds = Self::bounds_for_vertices(&vertices);
        Self {
            vertices,
            triangles,
            normals: Vec::new(),
            material: None,
            bounds,
        }
    }

    fn bounds_for_vertices(vertices: &[Vec3]) -> Option<(Vec3, Vec3)> {
        let first = *vertices.first()?;
        Some(vertices.iter().skip(1).fold((first, first), |(min, max), vertex| {
            (min.min(*vertex), max.max(*vertex))
        }))
    }

    fn intersects_bounds(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        let Some((bounds_min, bounds_max)) = self.bounds else {
            return false;
        };
        let origin = ray.origin();
        let direction = ray.direction();
        let mut near = t_min;
        let mut far = t_max;

        for axis in 0..3 {
            if direction[axis].abs() < 1e-8 {
                if origin[axis] < bounds_min[axis] || origin[axis] > bounds_max[axis] {
                    return false;
                }
                continue;
            }

            let inverse_direction = 1.0 / direction[axis];
            let mut first = (bounds_min[axis] - origin[axis]) * inverse_direction;
            let mut second = (bounds_max[axis] - origin[axis]) * inverse_direction;
            if first > second {
                std::mem::swap(&mut first, &mut second);
            }
            near = near.max(first);
            far = far.min(second);
            if far < near {
                return false;
            }
        }

        true
    }

    fn corners(&self, t: usize) -> [Vec3; 3] { // returns the three vertex positions of triangle t
        let [i, j, k] = self.triangles[t];
        [
            self.vertices[i as usize],
            self.vertices[j as usize],
            self.vertices[k as usize],
        ]
    }

    fn face_normal(&self, t: usize) -> Vec3 { // returns the normal of triangle t 
        let [a, b, c] = self.corners(t);
        (b - a).cross(c - a).normalize() // CCW (a, b, c) -> points out
    }

    pub fn compute_vertex_normals(&mut self) { // takes the average of the normals of all faces adjacent to each vertex
        let mut n = vec![Vec3::ZERO; self.vertices.len()];
        for (t, tri) in self.triangles.iter().enumerate() {
            let [a, b, c] = self.corners(t);
            let fnorm = (b - a).cross(c - a);
            for &v in tri {
                n[v as usize] += fnorm;
            } // every corner collects its face
        }
        self.normals = n.iter().map(|v| v.normalize()).collect();
    }

}

fn shading_normal(mesh: &PolyMesh, triangle: usize, beta: f32, gamma: f32) -> Vec3 { // interpolates the vertex normals of triangle t 
    let [i, j, k] = mesh.triangles[triangle];
    let alpha = 1.0 - beta - gamma;

    if mesh.normals.len() == mesh.vertices.len() {
        (alpha * mesh.normals[i as usize]
            + beta * mesh.normals[j as usize]
            + gamma * mesh.normals[k as usize])
            .normalize()
    } else {
        mesh.face_normal(triangle)
    }
}

fn hit_triangle(a: Vec3, b: Vec3, c: Vec3, e: Vec3, d: Vec3, t_min: f32, t_max: f32) // ray-triangle intersection
    -> Option<(f32, f32, f32)> {
        let e1 = b - a;
        let e2 = c - a;
        let p = d.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-8 { return None; } // ray parallel to plane
        let inv = 1.0 / det;
        let s = e - a;
        let beta = s.dot(p) * inv; // Cramer's rule, one unknown at a time...
        if beta < 0.0 || beta > 1.0 { return None; }
        let q = s.cross(e1);
        let gamma = d.dot(q) * inv; // ...bailing out as soon as one fails
        if gamma < 0.0 || beta + gamma > 1.0 { return None; } 
        let t = e2.dot(q) * inv;
        if t < t_min || t > t_max { return None; }
        Some((t, beta, gamma))
}

impl Hittable for PolyMesh { // returns the nearest intersection of the ray with any triangle in the mesh, if any
    fn hit<'a>(&'a self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord<'a>> {
        if !self.intersects_bounds(ray, t_min, t_max) {
            return None;
        }

        let e = ray.origin();
        let d = ray.direction();
        let mut best = None;
        let mut closest = t_max;
        for t in 0..self.triangles.len() {
            let [a, b, c] = self.corners(t);
            if let Some((th, beta, gamma)) = hit_triangle(a, b, c, e, d, t_min, closest) {
                closest = th; // only nearer hits from now on
                best = Some(HitRecord::new(
                    ray,
                    th,
                    ray.evaluate(th),
                    shading_normal(self, t, beta, gamma),
                    self.material.as_ref(),
                )
                .mesh_hit(t, beta, gamma)
            );
            }
        }
        best
    }
}

pub fn load_obj(text: &str) -> PolyMesh { // loads an obj file then triangulates any polygonal faces into triangles
    let mut mesh = PolyMesh::default();
    for line in text.lines() {
        let mut w = line.split_whitespace();
        match w.next() {
            Some("v") => {
                let p: Vec<f32> = w.map(|s| s.parse().unwrap()).collect();
                mesh.vertices.push(Vec3::new(p[0], p[1], p[2]));

            }
            Some("f") => {
                let idx: Vec<u32> = w.map(|s| s.split('/').next().unwrap() // "7/3/2" -> "7"
                                .parse::<u32>().unwrap() - 1)   // 1-based -> 0-based
                                .collect();
                for i in 1..idx.len() - 1 {
                    mesh.triangles.push([idx[0], idx[i], idx[i + 1]]);
                }
            }
            _ => {} // vt, vn, #, g, usemtl ... ignored for now
        }
    }
    mesh.bounds = PolyMesh::bounds_for_vertices(&mesh.vertices);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_vec3_near(actual: Vec3, expected: Vec3) {
        assert!(
            actual.distance(expected) < 1e-6,
            "expected {expected:?}, got {actual:?}"
        );
    }

    #[test]
    fn load_obj_triangulates_polygon_faces() {
        let mesh = load_obj(
            "\
            v 0 0 0\n\
            v 1 0 0\n\
            v 1 1 0\n\
            v 0 1 0\n\
            f 1 2 3 4\n",
        );

        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.triangles, vec![[0, 1, 2], [0, 2, 3]]);
    }

    #[test]
    fn compute_vertex_normals_averages_adjacent_face_normals() {
        let mut mesh = PolyMesh::new(
            vec![Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::new(0.0, 0.0, 1.0)],
            vec![[0, 1, 2], [0, 3, 1]],
        );

        mesh.compute_vertex_normals();

        let shared_normal = (Vec3::Z + Vec3::Y).normalize();
        assert_vec3_near(mesh.normals[0], shared_normal);
        assert_vec3_near(mesh.normals[1], shared_normal);
        assert_vec3_near(mesh.normals[2], Vec3::Z);
        assert_vec3_near(mesh.normals[3], Vec3::Y);
    }

    #[test]
    fn hit_returns_intersection_data_and_barycentrics() {
        let mesh = PolyMesh::new(
            vec![Vec3::ZERO, Vec3::X, Vec3::Y],
            vec![[0, 1, 2]],
        );
        let ray = Ray::new(Vec3::new(0.25, 0.25, 1.0), Vec3::NEG_Z);

        let hit = mesh.hit(&ray, 0.001, f32::INFINITY).unwrap();

        assert!((hit.t - 1.0).abs() < 1e-6);
        assert_vec3_near(hit.point, Vec3::new(0.25, 0.25, 0.0));
        assert_vec3_near(hit.normal, Vec3::Z);
        let mesh_hit = hit.mesh.unwrap();
        assert_eq!(mesh_hit.triangle, 0);
        assert!((mesh_hit.beta - 0.25).abs() < 1e-6);
        assert!((mesh_hit.gamma - 0.25).abs() < 1e-6);
    }

    #[test]
    fn hit_uses_face_normal_when_vertex_normals_are_missing() {
        let mesh = PolyMesh::new(
            vec![Vec3::ZERO, Vec3::X, Vec3::Y],
            vec![[0, 1, 2]],
        );
        let ray = Ray::new(Vec3::new(0.25, 0.25, 1.0), Vec3::NEG_Z);

        let hit = mesh.hit(&ray, 0.001, f32::INFINITY).unwrap();

        assert_vec3_near(hit.normal, Vec3::Z);
    }

    #[test]
    fn hit_rejects_points_outside_triangle_and_distance_limits() {
        let mesh = PolyMesh::new(
            vec![Vec3::ZERO, Vec3::X, Vec3::Y],
            vec![[0, 1, 2]],
        );
        let outside_ray = Ray::new(Vec3::new(0.8, 0.8, 1.0), Vec3::NEG_Z);
        let outside_bounds_ray = Ray::new(Vec3::new(2.0, 2.0, 1.0), Vec3::NEG_Z);
        let center_ray = Ray::new(Vec3::new(0.25, 0.25, 1.0), Vec3::NEG_Z);

        assert!(mesh.hit(&outside_ray, 0.001, f32::INFINITY).is_none());
        assert!(mesh
            .hit(&outside_bounds_ray, 0.001, f32::INFINITY)
            .is_none());
        assert!(mesh.hit(&center_ray, 1.1, f32::INFINITY).is_none());
        assert!(mesh.hit(&center_ray, 0.001, 0.9).is_none());
    }

    #[test]
    fn hit_returns_nearest_triangle() {
        let mesh = PolyMesh::new(
            vec![
                Vec3::ZERO,
                Vec3::X,
                Vec3::Y,
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 1.0),
                Vec3::new(0.0, 1.0, 1.0),
            ],
            vec![[0, 1, 2], [3, 4, 5]],
        );
        let ray = Ray::new(Vec3::new(0.25, 0.25, 2.0), Vec3::NEG_Z);

        let hit = mesh.hit(&ray, 0.001, f32::INFINITY).unwrap();

        assert!((hit.t - 1.0).abs() < 1e-6);
        assert_eq!(hit.mesh.unwrap().triangle, 1);
    }
}