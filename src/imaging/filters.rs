use image::{DynamicImage, Rgb, RgbImage};

use crate::imaging::FlipAxis;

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

/// `amount` ranges -100..100; 0 leaves the image unchanged.
pub fn contrast(img: &DynamicImage, amount: f32) -> RgbImage {
    img.adjust_contrast(amount.clamp(-100.0, 100.0)).to_rgb8()
}

/// `amount` ranges -100..100: -100 fully desaturates, 0 is unchanged,
/// positive values push colors away from their luminance.
pub fn saturation(img: &DynamicImage, amount: f32) -> RgbImage {
    let factor = ((100.0 + amount) / 100.0).max(0.0);
    let mut out = img.to_rgb8();
    for pixel in out.pixels_mut() {
        let [r, g, b] = pixel.0.map(|c| c as f32);
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        pixel.0 = [r, g, b].map(|c| (lum + (c - lum) * factor).clamp(0.0, 255.0) as u8);
    }
    out
}

pub fn hue_rotate(img: &DynamicImage, degrees: f32) -> RgbImage {
    img.huerotate(degrees.round() as i32).to_rgb8()
}

/// Sharpen via a Laplacian kernel scaled by `amount` (0 = no-op).
pub fn sharpen(img: &DynamicImage, amount: f32) -> RgbImage {
    let a = amount.clamp(0.0, 10.0);
    let kernel = [0.0, -a, 0.0, -a, 1.0 + 4.0 * a, -a, 0.0, -a, 0.0];
    img.filter3x3(&kernel).to_rgb8()
}

pub fn emboss(img: &DynamicImage) -> RgbImage {
    img.filter3x3(&[-2.0, -1.0, 0.0, -1.0, 1.0, 1.0, 0.0, 1.0, 2.0])
        .to_rgb8()
}

/// Mosaic effect: replaces each `block_size` square with its average color.
pub fn pixelate(img: &DynamicImage, block_size: u32) -> RgbImage {
    let src = img.to_rgb8();
    let (width, height) = src.dimensions();
    let block = block_size.max(2);
    let mut out = RgbImage::new(width, height);

    for by in (0..height).step_by(block as usize) {
        for bx in (0..width).step_by(block as usize) {
            let bw = block.min(width - bx);
            let bh = block.min(height - by);

            let mut sum = [0u64; 3];
            for y in by..by + bh {
                for x in bx..bx + bw {
                    let p = src.get_pixel(x, y);
                    sum[0] += p[0] as u64;
                    sum[1] += p[1] as u64;
                    sum[2] += p[2] as u64;
                }
            }
            let count = (bw * bh) as u64;
            let avg = Rgb(sum.map(|s| (s / count) as u8));

            for y in by..by + bh {
                for x in bx..bx + bw {
                    out.put_pixel(x, y, avg);
                }
            }
        }
    }

    out
}

/// Darkens toward the corners. `strength` in 0..=1.
pub fn vignette(img: &DynamicImage, strength: f64) -> RgbImage {
    let mut out = img.to_rgb8();
    let (width, height) = out.dimensions();
    let cx = width as f64 / 2.0;
    let cy = height as f64 / 2.0;
    let max_dist_sq = cx * cx + cy * cy;
    let strength = strength.clamp(0.0, 1.0);

    for (x, y, pixel) in out.enumerate_pixels_mut() {
        let dx = x as f64 - cx;
        let dy = y as f64 - cy;
        // Quadratic falloff keeps the center clean and darkens corners.
        let falloff = 1.0 - strength * (dx * dx + dy * dy) / max_dist_sq;
        for channel in pixel.0.iter_mut() {
            *channel = (*channel as f64 * falloff) as u8;
        }
    }

    out
}

/// Binary black/white split at `level`.
pub fn threshold(img: &DynamicImage, level: u8) -> RgbImage {
    let gray = img.to_luma8();
    let (width, height) = gray.dimensions();
    let mut out = RgbImage::new(width, height);
    for (x, y, pixel) in gray.enumerate_pixels() {
        let v = if pixel[0] >= level { 255 } else { 0 };
        out.put_pixel(x, y, Rgb([v, v, v]));
    }
    out
}

/// Quantizes each channel to `levels` evenly spaced values (2..=16).
pub fn posterize(img: &DynamicImage, levels: u8) -> RgbImage {
    let levels = levels.clamp(2, 16) as f32;
    let step = 255.0 / (levels - 1.0);
    let mut out = img.to_rgb8();
    for pixel in out.pixels_mut() {
        pixel.0 = pixel
            .0
            .map(|c| ((c as f32 / step).round() * step).clamp(0.0, 255.0) as u8);
    }
    out
}

/// Rotates by the nearest supported multiple of 90 degrees.
pub fn rotate(img: &DynamicImage, degrees: u16) -> RgbImage {
    match degrees % 360 {
        90 => img.rotate90().to_rgb8(),
        180 => img.rotate180().to_rgb8(),
        270 => img.rotate270().to_rgb8(),
        _ => img.to_rgb8(),
    }
}

pub fn flip(img: &DynamicImage, axis: FlipAxis) -> RgbImage {
    match axis {
        FlipAxis::Horizontal => img.fliph().to_rgb8(),
        FlipAxis::Vertical => img.flipv().to_rgb8(),
    }
}
