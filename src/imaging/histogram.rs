use image::{DynamicImage, Rgb, RgbImage};

/// Classic grayscale histogram equalization, stretching intensities across
/// the full 0-255 range based on the image's cumulative distribution.
pub fn histogram_equalization(img: &DynamicImage) -> RgbImage {
    let gray = img.to_luma8();
    let (width, height) = gray.dimensions();
    let total_pixels = (width * height) as f64;

    let mut histogram = [0u32; 256];
    for pixel in gray.pixels() {
        histogram[pixel[0] as usize] += 1;
    }

    let mut lut = [0u8; 256];
    let mut cumulative = 0.0;
    for (value, &count) in histogram.iter().enumerate() {
        cumulative += count as f64 / total_pixels;
        lut[value] = (cumulative * 255.0).round() as u8;
    }

    let mut out = RgbImage::new(width, height);
    for (x, y, pixel) in gray.enumerate_pixels() {
        let value = lut[pixel[0] as usize];
        out.put_pixel(x, y, Rgb([value, value, value]));
    }

    out
}
