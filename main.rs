use glam::{Vec3, vec3};
mod camera;
mod film;
mod hittable;
mod material;
mod plane;
mod ray;
mod render;
mod scene;
mod shape;
mod sphere;
mod polymesh;
fn main() {
    let mut scene = scene::Scene::new();
    let width = 1024;
    let height = 768;
    let target = vec3(0.75, 0.0, 0.0);
    let camera_origin = vec3(0.75, 1.0, -5.0);
    let camera = camera::Camera::new(
        camera_origin,
        target,
        Vec3::Y,
        40.0,
        width as f32 / height as f32,
    );
    const SIDES: usize = 16;
    let rings = [
        (0.45, 0.38),  // flat table edge
        (0.65, 0.18),  // girdle
        (0.40, -0.08), // upper pavilion
        (0.17, -0.32), // lower pavilion
    ];
    let mut vertices = Vec::new();
    for (radius, y) in rings {
        for i in 0..SIDES {
            let angle = std::f32::consts::TAU * i as f32 / SIDES as f32;
            vertices.push(vec3(radius * angle.cos(), y, radius * angle.sin()));
        }
    }

    let table_center = vertices.len() as u32;
    vertices.push(vec3(0.0, rings[0].1, 0.0));
    let culet = vertices.len() as u32;
    vertices.push(vec3(0.0, -0.5, 0.0));

    let mut triangles = Vec::new();
    for i in 0..SIDES {
        let next = (i + 1) % SIDES;
        // table
        triangles.push([table_center, next as u32, i as u32]);

        // crown and pavilion facet bands
        for ring in 0..rings.len() - 1 {
            let upper = (ring * SIDES) as u32;
            let lower = ((ring + 1) * SIDES) as u32;
            let top = upper + i as u32;
            let top_next = upper + next as u32;
            let bottom = lower + i as u32;
            let bottom_next = lower + next as u32;
            triangles.push([top, top_next, bottom_next]);
            triangles.push([top, bottom_next, bottom]);
        }

        let last_ring = ((rings.len() - 1) * SIDES) as u32; // lowest ring
        triangles.push([culet, last_ring + i as u32, last_ring + next as u32]);
    }

    let mut gemstone = polymesh::PolyMesh::new(vertices, triangles);
    gemstone.set_material(material::Material::new(
        vec3(0.1, 0.8, 0.9), // cyan color
        0.7,                 // specular strength
        48.0,                // shininess
    ));
    scene.add(gemstone);

    const EMERALD_SIDES: usize = 8;
    let emerald_center_x = 1.5;
    let emerald_rings = [
        (0.7, 0.34),  // table
        (1.0, 0.12),  // girdle
        (0.72, -0.12), // flat base
    ];
    let mut emerald_vertices = Vec::new();
    for (scale, y) in emerald_rings {
        let half_width = 0.65 * scale;
        let half_depth = 0.47 * scale;
        let clip = 0.14 * scale;
        let points = [
            vec3(-half_width + clip, y, -half_depth),
            vec3(half_width - clip, y, -half_depth),
            vec3(half_width, y, -half_depth + clip),
            vec3(half_width, y, half_depth - clip),
            vec3(half_width - clip, y, half_depth),
            vec3(-half_width + clip, y, half_depth),
            vec3(-half_width, y, half_depth - clip),
            vec3(-half_width, y, -half_depth + clip),
        ];
        for point in points {
            emerald_vertices.push(point + vec3(emerald_center_x, 0.0, 0.0));
        }
    }

    let table_center = emerald_vertices.len() as u32;
    emerald_vertices.push(vec3(emerald_center_x, emerald_rings[0].1, 0.0));
    let bottom_center = emerald_vertices.len() as u32;
    emerald_vertices.push(vec3(
        emerald_center_x,
        emerald_rings[emerald_rings.len() - 1].1,
        0.0,
    ));

    let mut emerald_triangles = Vec::new();
    for i in 0..EMERALD_SIDES {
        let next = (i + 1) % EMERALD_SIDES;
        emerald_triangles.push([table_center, next as u32, i as u32]);

        for ring in 0..emerald_rings.len() - 1 {
            let upper = (ring * EMERALD_SIDES) as u32;
            let lower = ((ring + 1) * EMERALD_SIDES) as u32;
            let top = upper + i as u32;
            let top_next = upper + next as u32;
            let bottom = lower + i as u32;
            let bottom_next = lower + next as u32;
            emerald_triangles.push([top, top_next, bottom_next]);
            emerald_triangles.push([top, bottom_next, bottom]);
        }

        let last_ring = ((emerald_rings.len() - 1) * EMERALD_SIDES) as u32;
        emerald_triangles.push([
            bottom_center,
            last_ring + i as u32,
            last_ring + next as u32,
        ]);
    }

    let mut emerald = polymesh::PolyMesh::new(emerald_vertices, emerald_triangles);
    emerald.set_material(material::Material::new(vec3(0.1, 0.7, 0.25), 0.65, 40.0));
    scene.add(emerald);

    let film = render::render(&camera, &scene, width, height);
    let output_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/render.png");
    film.save(
        output_path
            .to_str()
            .expect("output path must be valid UTF-8"),
    );
}
