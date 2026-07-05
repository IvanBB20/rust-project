use image::{GrayImage, Rgb, RgbImage};

const SOBEL_X: [[i32; 3]; 3] = [[1, 0, -1], [2, 0, -2], [1, 0, -1]];
const SOBEL_Y: [[i32; 3]; 3] = [[1, 2, 1], [0, 0, 0], [-1, -2, -1]];

/// Samples a grayscale pixel, clamping out-of-bounds coordinates to the
/// nearest edge pixel instead of treating borders as a special case.
fn sample_clamped(img: &GrayImage, x: i64, y: i64) -> i32 {
    let cx = x.clamp(0, img.width() as i64 - 1) as u32;
    let cy = y.clamp(0, img.height() as i64 - 1) as u32;
    img.get_pixel(cx, cy)[0] as i32
}

/// Sobel edge detection: https://en.wikipedia.org/wiki/Sobel_operator
pub fn edge_detect(img: &image::DynamicImage) -> RgbImage {
    let gray = img.to_luma8();
    let (width, height) = gray.dimensions();
    let mut out = RgbImage::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let mut gx = 0i32;
            let mut gy = 0i32;
            for ky in 0..3i64 {
                for kx in 0..3i64 {
                    let sample = sample_clamped(&gray, x as i64 + kx - 1, y as i64 + ky - 1);
                    gx += sample * SOBEL_X[ky as usize][kx as usize];
                    gy += sample * SOBEL_Y[ky as usize][kx as usize];
                }
            }
            let magnitude = ((gx * gx + gy * gy) as f64).sqrt().clamp(0.0, 255.0) as u8;
            out.put_pixel(x, y, Rgb([magnitude, magnitude, magnitude]));
        }
    }

    out
}
