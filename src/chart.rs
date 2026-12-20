use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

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

fn draw_line(
    buf: &mut [Rgba8Pixel],
    width: u32,
    height: u32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    color: Rgb,
    thickness: f32,
) {
    let min_x = (x0.min(x1) - thickness - 1.0).floor().max(0.0) as i32;
    let max_x = (x0.max(x1) + thickness + 1.0)
        .ceil()
        .min(width as f32 - 1.0) as i32;
    let min_y = (y0.min(y1) - thickness - 1.0).floor().max(0.0) as i32;
    let max_y = (y0.max(y1) + thickness + 1.0)
        .ceil()
        .min(height as f32 - 1.0) as i32;

    let dx = x1 - x0;
    let dy = y1 - y0;
    let len_sq = dx * dx + dy * dy;
    let half = thickness * 0.5;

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
            if dist < half + 0.85 {
                let coverage = (half + 0.85 - dist).clamp(0.0, 1.0);
                let idx = (py as u32 * width + px as u32) as usize;
                blend(&mut buf[idx], color, coverage);
            }
        }
    }
}

fn draw_circle(
    buf: &mut [Rgba8Pixel],
    width: u32,
    height: u32,
    cx: f32,
    cy: f32,
    radius: f32,
    color: Rgb,
) {
    let min_x = (cx - radius - 1.0).floor().max(0.0) as i32;
    let max_x = (cx + radius + 1.0).ceil().min(width as f32 - 1.0) as i32;
    let min_y = (cy - radius - 1.0).floor().max(0.0) as i32;
    let max_y = (cy + radius + 1.0).ceil().min(height as f32 - 1.0) as i32;

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let dist = ((px as f32 - cx).powi(2) + (py as f32 - cy).powi(2)).sqrt();
            if dist < radius + 0.85 {
                let coverage = (radius + 0.85 - dist).clamp(0.0, 1.0);
                let idx = (py as u32 * width + px as u32) as usize;
                blend(&mut buf[idx], color, coverage);
            }
        }
    }
}

fn catmull_rom(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

pub fn render(
    history: &[(f64, f64)],
    dark: bool,
    hover_idx: Option<usize>,
    req_width: u32,
    req_height: u32,
    scale_factor: f32,
) -> Image {
    let width = req_width.clamp(320, 2600);
    let height = req_height.clamp(100, 500);
    let scale = scale_factor.clamp(1.0, 2.0);

    let mut pixel_buffer = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    let buf = pixel_buffer.make_mut_slice();

    let bg_grid = if dark {
        Rgb(0x20, 0x27, 0x2B)
    } else {
        Rgb(0xE1, 0xE8, 0xE4)
    };
    let line_clr = if dark {
        Rgb(0x2F, 0x38, 0x3D)
    } else {
        Rgb(0xC6, 0xD0, 0xCA)
    };
    let surface = if dark {
        Rgb(0x14, 0x18, 0x1B)
    } else {
        Rgb(0xFF, 0xFF, 0xFF)
    };
    let green = if dark {
        Rgb(0x52, 0xE8, 0xAE)
    } else {
        Rgb(0x09, 0x7A, 0x54)
    };
    let blue = if dark {
        Rgb(0x78, 0xA6, 0xFF)
    } else {
        Rgb(0x27, 0x5E, 0xC2)
    };

    // 4 horizontal gridlines
    for i in 0..=3 {
        let y = 1 + ((height - 3) * i) / 3;
        for x in 0..width {
            let idx = (y * width + x) as usize;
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

    let pad_top = 6.0 * scale;
    let pad_bottom = 4.0 * scale;
    let usable_h = (height as f32 - pad_top - pad_bottom).max(1.0);

    let sample_y = |val: f64| -> f32 {
        (height as f32 - pad_bottom) - (val / maximum).clamp(0.0, 1.0) as f32 * usable_h
    };

    const SUBDIV: usize = 6;
    let smooth_len = 59 * SUBDIV + 1;

    // Draw upload (blue) first, then download (green) on top
    for (series, color) in [(1usize, blue), (0usize, green)] {
        let val_at = |i: isize| -> f64 {
            let idx = i.clamp(0, 59) as usize;
            if series == 0 {
                points[idx].0
            } else {
                points[idx].1
            }
        };

        let mut curve_y = Vec::with_capacity(smooth_len);
        for i in 0..59 {
            let p0 = val_at(i as isize - 1);
            let p1 = val_at(i as isize);
            let p2 = val_at(i as isize + 1);
            let p3 = val_at(i as isize + 2);
            for s in 0..SUBDIV {
                let t = s as f64 / SUBDIV as f64;
                let v = catmull_rom(p0, p1, p2, p3, t).max(0.0);
                curve_y.push(sample_y(v));
            }
        }
        curve_y.push(sample_y(val_at(59)));

        // Vertical gradient fill under smooth curve
        for x in 0..width {
            let pos = (x as f32 / (width - 1) as f32) * (smooth_len - 1) as f32;
            let i0 = pos.floor() as usize;
            let i1 = (i0 + 1).min(smooth_len - 1);
            let frac = pos - i0 as f32;
            let top_y = curve_y[i0] + (curve_y[i1] - curve_y[i0]) * frac;
            let y_start = top_y.max(0.0).ceil() as u32;
            let span = (height as f32 - top_y).max(1.0);

            for y in y_start..height {
                let t = 1.0 - (y as f32 - top_y) / span;
                let alpha = (t * t) * 0.16;
                if alpha > 0.004 {
                    let idx = (y * width + x) as usize;
                    blend(&mut buf[idx], color, alpha);
                }
            }
        }

        // Anti-aliased smooth curve stroke
        let thickness = (if series == 0 { 2.0 } else { 1.65 }) * scale;
        for i in 0..(smooth_len - 1) {
            let x0 = (i as f32 / (smooth_len - 1) as f32) * (width - 1) as f32;
            let x1 = ((i + 1) as f32 / (smooth_len - 1) as f32) * (width - 1) as f32;
            draw_line(
                buf,
                width,
                height,
                x0,
                curve_y[i],
                x1,
                curve_y[i + 1],
                color,
                thickness,
            );
        }
    }

    // Hover dashed crosshair & dots
    if let Some(hi) = hover_idx.filter(|&i| i < 60) {
        let hx = ((hi as f32 / 59.0) * (width - 1) as f32).round() as u32;
        let dash = (4.0 * scale).round().max(3.0) as u32;
        for y in 0..height {
            if (y / dash) % 2 == 0 {
                let idx = (y * width + hx.min(width - 1)) as usize;
                blend(&mut buf[idx], line_clr, 0.95);
            }
        }

        let fx = hx as f32;
        for (val, color) in [(points[hi].1, blue), (points[hi].0, green)] {
            let fy = sample_y(val);
            draw_circle(buf, width, height, fx, fy, 5.2 * scale, surface);
            draw_circle(buf, width, height, fx, fy, 3.6 * scale, color);
        }
    }

    Image::from_rgba8(pixel_buffer)
}
