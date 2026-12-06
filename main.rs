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
    let mut scene = scene::Scene::new();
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
    let film = render::render(&camera, &scene, width, height);
    let output_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/render.png");
    film.save(
        output_path
            .to_str()
            .expect("output path must be valid UTF-8"),
    );
}
