use image::{GrayImage, RgbImage};

const SOBEL_X: [[i32; 3]; 3] = [[1, 0, -1], [2, 0, -2], [1, 0, -1]];
const SOBEL_Y: [[i32; 3]; 3] = [[1, 2, 1], [0, 0, 0], [-1, -2, -1]];

/// Samples a grayscale pixel, clamping out-of-bounds coordinates to the
/// nearest edge pixel instead of treating borders as a special case.
fn sample_clamped(img: &GrayImage, x: i64, y: i64) -> i32 {
    let cx = x.clamp(0, img.width() as i64 - 1) as u32;
    let cy = y.clamp(0, img.height() as i64 - 1) as u32;
    img.get_pixel(cx, cy)[0] as i32
}

/// Full 3x3 convolution with clamped sampling; only used for border pixels.
fn sobel_at_border(gray: &GrayImage, x: u32, y: u32) -> (i32, i32) {
    let mut gx = 0i32;
    let mut gy = 0i32;
    for ky in 0..3i64 {
        for kx in 0..3i64 {
            let sample = sample_clamped(gray, x as i64 + kx - 1, y as i64 + ky - 1);
            gx += sample * SOBEL_X[ky as usize][kx as usize];
            gy += sample * SOBEL_Y[ky as usize][kx as usize];
        }
    }
    (gx, gy)
}

/// Sobel edge detection: https://en.wikipedia.org/wiki/Sobel_operator
///
/// Interior pixels take a fast path that indexes the raw grayscale buffer
/// directly (no per-sample bounds clamping); only the one-pixel border falls
/// back to clamped sampling.
pub fn edge_detect(img: &image::DynamicImage) -> RgbImage {
    let gray = img.to_luma8();
    let (width, height) = gray.dimensions();
    let mut out = RgbImage::new(width, height);
    if width == 0 || height == 0 {
        return out;
    }

    let w = width as usize;
    let src = gray.as_raw();
    let dst = out.as_mut();

    for y in 0..height as usize {
        let y_interior = y > 0 && y + 1 < height as usize;
        for x in 0..width as usize {
            let (gx, gy) = if y_interior && x > 0 && x + 1 < w {
                let i = y * w + x;
                let tl = src[i - w - 1] as i32;
                let t = src[i - w] as i32;
                let tr = src[i - w + 1] as i32;
                let l = src[i - 1] as i32;
                let r = src[i + 1] as i32;
                let bl = src[i + w - 1] as i32;
                let b = src[i + w] as i32;
                let br = src[i + w + 1] as i32;
                (tl + 2 * l + bl - tr - 2 * r - br, tl + 2 * t + tr - bl - 2 * b - br)
            } else {
                sobel_at_border(&gray, x as u32, y as u32)
            };

            let magnitude = ((gx * gx + gy * gy) as f64).sqrt().clamp(0.0, 255.0) as u8;
            let o = (y * w + x) * 3;
            dst[o] = magnitude;
            dst[o + 1] = magnitude;
            dst[o + 2] = magnitude;
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, Rgb};

    #[test]
    fn flat_image_has_no_edges() {
        let img = DynamicImage::ImageRgb8(RgbImage::from_pixel(8, 8, Rgb([120, 120, 120])));
        let edges = edge_detect(&img);
        assert!(edges.pixels().all(|p| p[0] == 0));
    }

    #[test]
    fn vertical_step_produces_edge() {
        let mut buf = RgbImage::new(8, 8);
        for (x, _, p) in buf.enumerate_pixels_mut() {
            let v = if x < 4 { 0 } else { 255 };
            *p = Rgb([v, v, v]);
        }
        let edges = edge_detect(&DynamicImage::ImageRgb8(buf));
        assert!(edges.get_pixel(4, 4)[0] > 0);
        assert_eq!(edges.get_pixel(1, 4)[0], 0);
    }
}
