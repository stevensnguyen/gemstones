use glam::Vec3 as Color;
pub struct Film {
    width: u32,         // horizontal resolution, pixels
    height: u32,        // vertical resolution, pixels
    pixels: Vec<Color>, // row-major; index = y * width + x
}

impl Film {
    pub fn new(width: u32, height: u32) -> Self {
        let black = Color::new(0.0, 0.0, 0.0);
        let pixels = vec![black; (width * height) as usize];
        Self {
            width,
            height,
            pixels,
        }
    }
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        let index = (y * self.width + x) as usize;
        self.pixels[index] = color;
    }
    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        let index = (y * self.width + x) as usize;
        self.pixels[index]
    }
    pub fn save(&self, path: &str) {
        let mut img = image::RgbImage::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.get_pixel(x, y);
                let r = (color.x.clamp(0.0, 1.0) * 255.0) as u8;
                let g = (color.y.clamp(0.0, 1.0) * 255.0) as u8;
                let b = (color.z.clamp(0.0, 1.0) * 255.0) as u8;
                img.put_pixel(x, self.height - 1 - y, image::Rgb([r, g, b]));
            }
        }
        img.save(path).unwrap();
    }
}

mod tests {
    use super::*;

    #[test]
    fn test_film() {
        let mut film = Film::new(2, 2);
        let red = Color::new(1.0, 0.0, 0.0);
        let green = Color::new(0.0, 1.0, 0.0);
        let blue = Color::new(0.0, 0.0, 1.0);
        let white = Color::new(1.0, 1.0, 1.0);

        film.set_pixel(0, 0, red);
        film.set_pixel(1, 0, green);
        film.set_pixel(0, 1, blue);
        film.set_pixel(1, 1, white);

        assert_eq!(film.get_pixel(0, 0), red);
        assert_eq!(film.get_pixel(1, 0), green);
        assert_eq!(film.get_pixel(0, 1), blue);
        assert_eq!(film.get_pixel(1, 1), white);
    }

    #[test]
    fn test_write_image() {
        let mut film = Film::new(2, 2);
        let red = Color::new(1.0, 0.0, 0.0);
        let green = Color::new(0.0, 1.0, 0.0);
        let blue = Color::new(0.0, 0.0, 1.0);
        let white = Color::new(1.0, 1.0, 1.0);

        film.set_pixel(0, 0, red);
        film.set_pixel(1, 0, green);
        film.set_pixel(0, 1, blue);
        film.set_pixel(1, 1, white);

        film.save("test_image.png");
    }
}
