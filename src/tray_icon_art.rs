//! Draws the tray icon in code: a blue rounded square with a white "one link, two paths" fork.

use crate::win32::{self, HICON, ICONINFO};

const BACKGROUND_RGB: (u8, u8, u8) = (37, 99, 235);
const CORNER_RADIUS: f32 = 0.22;
const STROKE_HALF_WIDTH: f32 = 0.055;
const DOT_RADIUS: f32 = 0.1;

// Fork geometry in a 0..1 square: a source dot on the left splitting toward two dots on the right.
const SOURCE: (f32, f32) = (0.26, 0.5);
const SPLIT: (f32, f32) = (0.48, 0.5);
const UPPER_END: (f32, f32) = (0.74, 0.28);
const LOWER_END: (f32, f32) = (0.74, 0.72);

pub fn create_icon() -> HICON {
    let size = unsafe { win32::GetSystemMetrics(win32::SM_CXSMICON) }.clamp(16, 64) as usize;
    let pixels = render_bgra(size);

    // Monochrome AND-mask rows are padded to 16 bits; all zero means "use the color alpha".
    let mask_row_bytes = size.div_ceil(16) * 2;
    let mask = vec![0u8; mask_row_bytes * size];

    unsafe {
        let color = win32::CreateBitmap(size as i32, size as i32, 1, 32, pixels.as_ptr().cast());
        let mask = win32::CreateBitmap(size as i32, size as i32, 1, 1, mask.as_ptr().cast());
        let info = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = win32::CreateIconIndirect(&info);
        win32::DeleteObject(color);
        win32::DeleteObject(mask);
        icon
    }
}

/// Top-down BGRA pixels with straight (not premultiplied) alpha.
fn render_bgra(size: usize) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(size * size * 4);
    let pixel_size = 1.0 / size as f32;

    for row in 0..size {
        for column in 0..size {
            let point = ((column as f32 + 0.5) * pixel_size, (row as f32 + 0.5) * pixel_size);
            let background_alpha = coverage(rounded_square_distance(point), pixel_size);
            let fork_alpha = coverage(fork_distance(point), pixel_size);

            let mix = |base: u8| (base as f32 + (255.0 - base as f32) * fork_alpha).round() as u8;
            let (red, green, blue) = BACKGROUND_RGB;
            pixels.extend_from_slice(&[mix(blue), mix(green), mix(red), (background_alpha * 255.0).round() as u8]);
        }
    }
    pixels
}

/// Turns a signed distance into anti-aliased coverage (1 inside, 0 outside).
fn coverage(signed_distance: f32, pixel_size: f32) -> f32 {
    (0.5 - signed_distance / pixel_size).clamp(0.0, 1.0)
}

fn rounded_square_distance((x, y): (f32, f32)) -> f32 {
    let half_extent = 0.5 - CORNER_RADIUS;
    let dx = ((x - 0.5).abs() - half_extent).max(0.0);
    let dy = ((y - 0.5).abs() - half_extent).max(0.0);
    (dx * dx + dy * dy).sqrt() - CORNER_RADIUS
}

fn fork_distance(point: (f32, f32)) -> f32 {
    let strokes = [
        segment_distance(point, SOURCE, SPLIT),
        segment_distance(point, SPLIT, UPPER_END),
        segment_distance(point, SPLIT, LOWER_END),
    ]
    .into_iter()
    .fold(f32::MAX, f32::min)
        - STROKE_HALF_WIDTH;

    let dots = [SOURCE, UPPER_END, LOWER_END]
        .into_iter()
        .map(|center| distance(point, center) - DOT_RADIUS)
        .fold(f32::MAX, f32::min);

    strokes.min(dots)
}

fn segment_distance(point: (f32, f32), start: (f32, f32), end: (f32, f32)) -> f32 {
    let (px, py) = (point.0 - start.0, point.1 - start.1);
    let (sx, sy) = (end.0 - start.0, end.1 - start.1);
    let along = ((px * sx + py * sy) / (sx * sx + sy * sy)).clamp(0.0, 1.0);
    distance(point, (start.0 + sx * along, start.1 + sy * along))
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}
