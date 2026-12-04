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
fn main() {
    let earth_map_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/earth-map.jpg"); // path to the earth-map.jpg image file
    let earth_map = image::open(&earth_map_path) // load the earth-map.jpg image file
        .expect("Failed to load earth-map.jpg")
        .to_rgb8();
    let mut scene = scene::Scene::new();
    let sphere = sphere::Sphere::new(
        vec3(0.0, 1.9, 0.1),
        1.0,
        material::Material::new(vec3(0.5, 0.5, 0.5), 0.3, 32.0).with_diffuse_texture(earth_map),
    ); // create a sphere with the earth-map texture
    scene.add(sphere);
    let width = 1024;
    let height = 768;
    let target = vec3(0.0, 1.9, 0.1);
    let camera_origin = vec3(-2.3, 1.0, -5.3);
    let camera = camera::Camera::new(
        camera_origin,
        target,
        Vec3::Y,
        30.0,
        width as f32 / height as f32,
    );
    let view_direction = (target - camera_origin).normalize();
    let view_right = view_direction.cross(Vec3::Y).normalize();
    let view_up = view_right.cross(view_direction).normalize();
    let star_offsets = [
        (-0.31, 0.20),
        (-0.22, -0.15),
        (-0.13, 0.08),
        (-0.05, -0.23),
        (0.04, 0.18),
        (0.12, -0.08),
        (0.20, 0.24),
        (0.29, -0.19),
        (0.33, 0.03),
        (-0.34, -0.02),
        (-0.27, 0.12),
        (-0.17, -0.24),
        (-0.09, -0.09),
        (0.02, -0.02),
        (0.10, 0.12),
        (0.18, -0.24),
        (0.25, 0.08),
        (0.31, 0.21),
    ];
    for (horizontal, vertical) in star_offsets {
        let direction = (view_direction + horizontal * view_right + vertical * view_up).normalize();
        let mut star_material = material::Material::new(Vec3::ZERO, 0.0, 1.0);
        star_material.emission = Vec3::ONE;
        scene.add(sphere::Sphere::new(
            camera_origin + direction * 100.0,
            0.05,
            star_material,
        ));
    }
    let film = render::render(&camera, &scene, width, height);
    let output_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/render.png");
    film.save(
        output_path
            .to_str()
            .expect("output path must be valid UTF-8"),
    );
}
