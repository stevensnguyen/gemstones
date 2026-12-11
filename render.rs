use crate::camera::Camera;
use crate::film::Film;
use crate::scene::Scene;
use glam::Vec3;

pub fn render(camera: &Camera, scene: &Scene, width: u32, height: u32) -> Film {
    let mut film = Film::new(width, height);
    let lights = [
        Vec3::new(3.5, 3.5, -3.5),
        Vec3::new(4.5, 3.5, -3.5),
        Vec3::new(3.5, 3.5, -2.5),
        Vec3::new(4.5, 3.5, -2.5),
        Vec3::new(-3.5, 3.5, -3.0),
    ];
    for y in 0..height {
        for x in 0..width {
            let (s, t) = pixel_to_uv(x, y, width, height); // normalized [0,1] coords
            let ray = camera.ray(s, t); // primary ray
            let color = scene.color(&ray, 0, &lights);
            film.set_pixel(x, y, color); // stores result
        }
    }

    film
}

fn pixel_to_uv(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
    (
        (x as f32 + 0.5) / width as f32,
        (y as f32 + 0.5) / height as f32,
    )
}
