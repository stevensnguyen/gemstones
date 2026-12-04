use crate::camera::Camera;
use crate::film::Film;
use crate::scene::Scene;
use glam::Vec3;

pub fn render(camera: &Camera, scene: &Scene, width: u32, height: u32) -> Film {
    let mut film = Film::new(width, height);
    let background = Vec3::ZERO;
    let lights = [
        Vec3::new(2.0, 6.3, 4.0),
        Vec3::new(-6.0, 5.5, 7.0),
        Vec3::new(0.0, 7.0, -6.0),
    ];
    for y in 0..height {
        for x in 0..width {
            let (s, t) = pixel_to_uv(x, y, width, height); // normalized [0,1] coords
            let ray = camera.ray(s, t); // primary ray
            let color = match scene.hit(&ray, 0.001, f32::INFINITY) {
                Some(hit) => match hit.material {
                    Some(material) => material.shade_pixel(&hit, &ray, &lights, scene),
                    None => hit.normal * 0.5 + Vec3::splat(0.5),
                },
                None => background,
            };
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
