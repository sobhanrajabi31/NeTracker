use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

const WIDTH: u32 = 880;
const HEIGHT: u32 = 156;

#[derive(Clone, Copy)]
struct Rgb(u8, u8, u8);

fn blend(dst: &mut Rgba8Pixel, src: Rgb, alpha: f32) {
    let a = alpha.clamp(0.0, 1.0);
    let inv = 1.0 - a;
    dst.r = (dst.r as f32 * inv + src.0 as f32 * a) as u8;
    dst.g = (dst.g as f32 * inv + src.1 as f32 * a) as u8;
    dst.b = (dst.b as f32 * inv + src.2 as f32 * a) as u8;
    dst.a = (dst.a as f32 + (255.0 - dst.a as f32) * a).min(255.0) as u8;
}

fn draw_line(buf: &mut [Rgba8Pixel], x0: f32, y0: f32, x1: f32, y1: f32, color: Rgb, thickness: f32) {
    let min_x = (x0.min(x1) - thickness - 1.0).floor().max(0.0) as i32;
    let max_x = (x0.max(x1) + thickness + 1.0).ceil().min(WIDTH as f32 - 1.0) as i32;
    let min_y = (y0.min(y1) - thickness - 1.0).floor().max(0.0) as i32;
    let max_y = (y0.max(y1) + thickness + 1.0).ceil().min(HEIGHT as f32 - 1.0) as i32;

    let dx = x1 - x0;
    let dy = y1 - y0;
    let len_sq = dx * dx + dy * dy;

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let t = if len_sq > 0.0001 {
                (((px as f32 - x0) * dx + (py as f32 - y0) * dy) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let cx = x0 + t * dx;
            let cy = y0 + t * dy;
            let dist = ((px as f32 - cx).powi(2) + (py as f32 - cy).powi(2)).sqrt();
            let half = thickness * 0.5;
            if dist < half + 0.8 {
                let coverage = (half + 0.8 - dist).clamp(0.0, 1.0);
                let idx = (py as u32 * WIDTH + px as u32) as usize;
                blend(&mut buf[idx], color, coverage);
            }
        }
    }
}

fn draw_circle(buf: &mut [Rgba8Pixel], cx: f32, cy: f32, radius: f32, color: Rgb) {
    let min_x = (cx - radius - 1.0).floor().max(0.0) as i32;
    let max_x = (cx + radius + 1.0).ceil().min(WIDTH as f32 - 1.0) as i32;
    let min_y = (cy - radius - 1.0).floor().max(0.0) as i32;
    let max_y = (cy + radius + 1.0).ceil().min(HEIGHT as f32 - 1.0) as i32;

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let dist = ((px as f32 - cx).powi(2) + (py as f32 - cy).powi(2)).sqrt();
            if dist < radius + 0.8 {
                let coverage = (radius + 0.8 - dist).clamp(0.0, 1.0);
                let idx = (py as u32 * WIDTH + px as u32) as usize;
                blend(&mut buf[idx], color, coverage);
            }
        }
    }
}

pub fn render(history: &[(f64, f64)], dark: bool, hover_idx: Option<usize>) -> Image {
    let mut pixel_buffer = SharedPixelBuffer::<Rgba8Pixel>::new(WIDTH, HEIGHT);
    let buf = pixel_buffer.make_mut_slice();

    let bg_grid = if dark { Rgb(0x20, 0x27, 0x2B) } else { Rgb(0xE1, 0xE8, 0xE4) };
    let line_clr = if dark { Rgb(0x2F, 0x38, 0x3D) } else { Rgb(0xC6, 0xD0, 0xCA) };
    let surface = if dark { Rgb(0x14, 0x18, 0x1B) } else { Rgb(0xFF, 0xFF, 0xFF) };
    let green = if dark { Rgb(0x52, 0xE8, 0xAE) } else { Rgb(0x09, 0x7A, 0x54) };
    let blue = if dark { Rgb(0x78, 0xA6, 0xFF) } else { Rgb(0x27, 0x5E, 0xC2) };

    // 4 horizontal gridlines
    for i in 0..=3 {
        let y = 1 + ((HEIGHT - 3) * i) / 3;
        for x in 0..WIDTH {
            let idx = (y * WIDTH + x) as usize;
            blend(&mut buf[idx], bg_grid, 1.0);
        }
    }

    let mut points = [(0.0_f64, 0.0_f64); 60];
    let take = history.len().min(60);
    let offset = 60 - take;
    for (i, sample) in history.iter().rev().take(take).rev().enumerate() {
        points[offset + i] = *sample;
    }

    let peak = points
        .iter()
        .flat_map(|(d, u)| [*d, *u])
        .fold(0.0_f64, f64::max);
    let maximum = peak.max(1024.0) * 1.15;

    let sample_y = |val: f64| -> f32 {
        (HEIGHT as f32 - 4.0) - (val / maximum).clamp(0.0, 1.0) as f32 * (HEIGHT as f32 - 12.0)
    };

    // Draw upload (blue) first, then download (green) on top
    for (series, color) in [(1usize, blue), (0usize, green)] {
        // Vertical gradient fill
        for x in 0..WIDTH {
            let pos = (x as f32 / (WIDTH - 1) as f32) * 59.0;
            let i0 = pos.floor() as usize;
            let i1 = (i0 + 1).min(59);
            let frac = pos - i0 as f32;
            let v0 = if series == 0 { points[i0].0 } else { points[i0].1 };
            let v1 = if series == 0 { points[i1].0 } else { points[i1].1 };
            let top_y = sample_y(v0 + (v1 - v0) * frac as f64);
            let y_start = top_y.max(0.0).ceil() as u32;
            let span = (HEIGHT as f32 - top_y).max(1.0);

            for y in y_start..HEIGHT {
                let t = 1.0 - (y as f32 - top_y) / span;
                let alpha = (t * t) * 0.16;
                if alpha > 0.004 {
                    let idx = (y * WIDTH + x) as usize;
                    blend(&mut buf[idx], color, alpha);
                }
            }
        }

        // Anti-aliased polyline
        let thickness = if series == 0 { 2.1 } else { 1.75 };
        for i in 0..59 {
            let x0 = (i as f32 / 59.0) * (WIDTH - 1) as f32;
            let x1 = ((i + 1) as f32 / 59.0) * (WIDTH - 1) as f32;
            let v0 = if series == 0 { points[i].0 } else { points[i].1 };
            let v1 = if series == 0 { points[i + 1].0 } else { points[i + 1].1 };
            draw_line(buf, x0, sample_y(v0), x1, sample_y(v1), color, thickness);
        }
    }

    // Hover dashed crosshair & dots
    if let Some(hi) = hover_idx.filter(|&i| i < 60) {
        let hx = ((hi as f32 / 59.0) * (WIDTH - 1) as f32).round() as u32;
        for y in 0..HEIGHT {
            if (y / 4) % 2 == 0 {
                let idx = (y * WIDTH + hx.min(WIDTH - 1)) as usize;
                blend(&mut buf[idx], line_clr, 0.95);
            }
        }

        let fx = hx as f32;
        for (val, color) in [(points[hi].1, blue), (points[hi].0, green)] {
            let fy = sample_y(val);
            draw_circle(buf, fx, fy, 5.0, surface);
            draw_circle(buf, fx, fy, 3.6, color);
        }
    }

    Image::from_rgba8(pixel_buffer)
}
