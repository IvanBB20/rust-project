use image::{DynamicImage, RgbImage};

pub fn grayscale(img: &DynamicImage) -> RgbImage {
    img.grayscale().to_rgb8()
}

pub fn invert(img: &DynamicImage) -> RgbImage {
    let mut out = img.to_rgb8();
    for pixel in out.pixels_mut() {
        pixel[0] = 255 - pixel[0];
        pixel[1] = 255 - pixel[1];
        pixel[2] = 255 - pixel[2];
    }
    out
}

pub fn brightness(img: &DynamicImage, delta: i32) -> RgbImage {
    let mut out = img.to_rgb8();
    for pixel in out.pixels_mut() {
        for channel in pixel.0.iter_mut() {
            *channel = (*channel as i32 + delta).clamp(0, 255) as u8;
        }
    }
    out
}

pub fn blur(img: &DynamicImage, sigma: f32) -> RgbImage {
    img.blur(sigma).to_rgb8()
}

pub fn sepia(img: &DynamicImage) -> RgbImage {
    let mut out = img.to_rgb8();
    for pixel in out.pixels_mut() {
        let [r, g, b] = pixel.0.map(|c| c as f32);
        pixel.0 = [
            (r * 0.393 + g * 0.769 + b * 0.189).min(255.0) as u8,
            (r * 0.349 + g * 0.686 + b * 0.168).min(255.0) as u8,
            (r * 0.272 + g * 0.534 + b * 0.131).min(255.0) as u8,
        ];
    }
    out
}
