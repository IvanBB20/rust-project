use image::{Rgb, RgbImage};

/// Average per-channel difference between two colors, as a percentage of the
/// full 0-255 range.
fn color_distance_percent(a: Rgb<u8>, b: Rgb<u8>) -> f64 {
    let channel_diff = |i: usize| (a[i] as i32 - b[i] as i32).unsigned_abs() as f64 / 255.0;
    (channel_diff(0) + channel_diff(1) + channel_diff(2)) / 3.0 * 100.0
}

/// Paint-bucket style flood fill starting at `start`, replacing every
/// connected pixel within `tolerance` percent of the starting pixel's color.
pub fn flood_fill(
    img: &RgbImage,
    start: (u32, u32),
    fill_color: Rgb<u8>,
    tolerance: f64,
) -> RgbImage {
    let (width, height) = img.dimensions();
    let mut out = img.clone();

    if start.0 >= width || start.1 >= height {
        return out;
    }

    let target_color = *out.get_pixel(start.0, start.1);
    if target_color == fill_color {
        return out;
    }

    let mut visited = vec![false; (width * height) as usize];
    let mut stack = vec![start];

    while let Some((x, y)) = stack.pop() {
        let idx = (y * width + x) as usize;
        if visited[idx] {
            continue;
        }
        if color_distance_percent(*out.get_pixel(x, y), target_color) > tolerance {
            continue;
        }

        visited[idx] = true;
        out.put_pixel(x, y, fill_color);

        if x + 1 < width {
            stack.push((x + 1, y));
        }
        if x > 0 {
            stack.push((x - 1, y));
        }
        if y + 1 < height {
            stack.push((x, y + 1));
        }
        if y > 0 {
            stack.push((x, y - 1));
        }
    }

    out
}
