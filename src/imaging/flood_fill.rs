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

    // Marking pixels as visited when they are *pushed* (not popped) keeps
    // each pixel on the stack at most once, which bounds memory and avoids
    // redundant pops on large fills.
    let mut visited = vec![false; (width * height) as usize];
    let mut stack = vec![start];
    visited[(start.1 * width + start.0) as usize] = true;

    while let Some((x, y)) = stack.pop() {
        if color_distance_percent(*out.get_pixel(x, y), target_color) > tolerance {
            continue;
        }

        out.put_pixel(x, y, fill_color);

        let mut push = |nx: u32, ny: u32, stack: &mut Vec<(u32, u32)>| {
            let idx = (ny * width + nx) as usize;
            if !visited[idx] {
                visited[idx] = true;
                stack.push((nx, ny));
            }
        };

        if x + 1 < width {
            push(x + 1, y, &mut stack);
        }
        if x > 0 {
            push(x - 1, y, &mut stack);
        }
        if y + 1 < height {
            push(x, y + 1, &mut stack);
        }
        if y > 0 {
            push(x, y - 1, &mut stack);
        }
    }

    out
}
