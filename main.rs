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
    const FLOOR_Y: f32 = -0.505;
    let width = 1024;
    let height = 768;
    let target = vec3(1.5, 0.0, 0.0);
    let camera_origin = vec3(1.5, 1.0, -4.8);
    let camera = camera::Camera::new(
        camera_origin,
        target,
        Vec3::Y,
        40.0,
        width as f32 / height as f32,
    );
    const SIDES: usize = 16;
    let rings = [ // each tuple is (radius, y) of a ring of vertices
        (0.0, 0.45),   // table center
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
    vertices.push(vec3(0.0, FLOOR_Y, 0.0));
    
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

    let lay_angle = ((rings[1].1 - FLOOR_Y) / rings[1].0).atan();
    let (sin_angle, cos_angle) = lay_angle.sin_cos();
    for vertex in &mut vertices {
        let p = *vertex;
        *vertex = vec3(
            cos_angle * p.x - sin_angle * p.y,
            sin_angle * p.x + cos_angle * p.y,
            p.z,
        );
    }
    let min_y = vertices.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    for vertex in &mut vertices {
        vertex.y += FLOOR_Y - min_y;
    }

    let mut gemstone = polymesh::PolyMesh::new(vertices, triangles);
    gemstone.set_material(material::GEMSTONE_DIAMOND);
    scene.add(gemstone);

    const EMERALD_SIDES: usize = 8;
    let emerald_center_x = 1.5;
    let emerald_rings = [
        (0.7, -0.04), // table
        (1.0, -0.26), // girdle
        (0.72, -0.50), // flat base
    ];
    let mut emerald_vertices = Vec::new();
    for (scale, y) in emerald_rings { // scale is radius of ring
        let half_width = 0.65 * scale;  
        let half_depth = 0.47 * scale;
        let clip = 0.14 * scale; // amount to clip corners of rectangle to make octagon
        let points = [ 
            vec3(-half_width + clip, y, -half_depth),
            vec3(half_width - clip, y, -half_depth),
            vec3(half_width, y, -half_depth + clip),
            vec3(half_width, y, half_depth - clip),
            vec3(half_width - clip, y, half_depth),
            vec3(-half_width + clip, y, half_depth),
            vec3(-half_width, y, half_depth - clip),
            vec3(-half_width, y, -half_depth + clip),
        ]; // 8 points of octagon in clockwise order
        for point in points { // add each point to the vertex list, offset by emerald_center_x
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
    emerald.set_material(material::GEMSTONE_EMERALD);
    scene.add(emerald);

    const CABOCHON_SIDES: usize = 16;
    const CABOCHON_RADIUS: f32 = 0.65;
    const DOME_HEIGHT: f32 = 0.38;
    const BASE_Y: f32 = -0.38;
    let cabochon_center_x = 3.0;
    let mut cabochon_vertices = vec![vec3(
        cabochon_center_x,
        BASE_Y + DOME_HEIGHT,
        0.0,
    )];
    let mut dome_ring_bases = Vec::new();
    for radius in [0.12, 0.24, 0.36, 0.48, 0.58, CABOCHON_RADIUS] {
        let y = BASE_Y + DOME_HEIGHT * (1.0 - (radius / CABOCHON_RADIUS).powi(2)).sqrt();
        let ring_base = cabochon_vertices.len() as u32;
        dome_ring_bases.push(ring_base);
        for i in 0..CABOCHON_SIDES {
            let angle = std::f32::consts::TAU * i as f32 / CABOCHON_SIDES as f32;
            cabochon_vertices.push(vec3(
                cabochon_center_x + radius * angle.cos(),
                y,
                radius * angle.sin(),
            ));
        }
    }

    let mut cabochon_triangles = Vec::new();
    for i in 0..CABOCHON_SIDES {
        let next = (i + 1) % CABOCHON_SIDES;
        cabochon_triangles.push([
            0,
            dome_ring_bases[0] + next as u32,
            dome_ring_bases[0] + i as u32,
        ]);
    }
    for pair in dome_ring_bases.windows(2) {
        for i in 0..CABOCHON_SIDES {
            let next = (i + 1) % CABOCHON_SIDES;
            let top = pair[0] + i as u32;
            let top_next = pair[0] + next as u32;
            let bottom = pair[1] + i as u32;
            let bottom_next = pair[1] + next as u32;
            cabochon_triangles.push([top, top_next, bottom_next]);
            cabochon_triangles.push([top, bottom_next, bottom]);
        }
    }

    let dome_edge = dome_ring_bases[dome_ring_bases.len() - 1];
    let base_ring = cabochon_vertices.len() as u32;
    for i in 0..CABOCHON_SIDES {
        let angle = std::f32::consts::TAU * i as f32 / CABOCHON_SIDES as f32;
        cabochon_vertices.push(vec3(
            cabochon_center_x + CABOCHON_RADIUS * angle.cos(),
            BASE_Y - 0.12,
            CABOCHON_RADIUS * angle.sin(),
        ));
    }

    for i in 0..CABOCHON_SIDES {
        let next = (i + 1) % CABOCHON_SIDES;
        let top = dome_edge + i as u32;
        let top_next = dome_edge + next as u32;
        let bottom = base_ring + i as u32;
        let bottom_next = base_ring + next as u32;
        cabochon_triangles.push([top, top_next, bottom_next]);
        cabochon_triangles.push([top, bottom_next, bottom]);
    }

    let bottom_center = cabochon_vertices.len() as u32;
    cabochon_vertices.push(vec3(cabochon_center_x, BASE_Y - 0.12, 0.0));
    for i in 0..CABOCHON_SIDES {
        let next = (i + 1) % CABOCHON_SIDES;
        cabochon_triangles.push([
            bottom_center,
            base_ring + i as u32,
            base_ring + next as u32,
        ]);
    }

    let mut cabochon = polymesh::PolyMesh::new(cabochon_vertices, cabochon_triangles);
    cabochon.compute_vertex_normals();
    cabochon.set_material(material::GEMSTONE_CARBOCHON);
    scene.add(cabochon);

    scene.add(plane::Plane::new(
        FLOOR_Y,
        Vec3::Y,
        material::Material::new(Vec3::splat(0.72), 0.1, 24.0),
    ));

    let film = render::render(&camera, &scene, width, height);
    let output_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/render.png");
    film.save(
        output_path
            .to_str()
            .expect("output path must be valid UTF-8"),
    );
}
