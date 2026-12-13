//! Embedded monochrome UI SVG icons, brand emblem, and programmatic window icon.

use iced::widget::svg;
use iced::{Color, Element, Theme};

const BRAND_EMBLEM_BYTES: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512">
  <rect x="16" y="16" width="480" height="480" rx="108" ry="108" fill="#14161B" stroke="#2B313C" stroke-width="10"/>
  <path d="M 256 96 L 374 136 L 374 246 C 374 330 320 386 256 416 C 192 386 138 330 138 246 L 138 136 Z"
        fill="#4FD6C0" fill-opacity="0.10"
        stroke="#4FD6C0" stroke-width="24" stroke-linejoin="round" stroke-linecap="round"/>
  <path d="M 256 196
           A 30 30 0 1 1 241.5 252.3
           L 234 318
           A 6 6 0 0 0 240 324
           L 272 324
           A 6 6 0 0 0 278 318
           L 270.5 252.3
           A 30 30 0 0 1 256 196 Z"
        fill="#4FD6C0"/>
</svg>"##;

pub const SHIELD_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M12 2L4 5v6.09c0 5.05 3.41 9.76 8 10.91 4.59-1.15 8-5.86 8-10.91V5l-8-3zm0 17.93c-3.45-1.03-6-4.8-6-8.84V6.39l6-2.25 6 2.25v4.7c0 4.04-2.55 7.81-6 8.84z"/>
  <path fill="#000000" d="M10.6 13.4l-1.9-1.9-1.4 1.4 3.3 3.3 6.1-6.1-1.4-1.4z"/>
</svg>"##;

pub const WARNING_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M12 3L1 21h22L12 3zm0 4.1L19.53 19H4.47L12 7.1zm-1 3.9v4h2v-4h-2zm0 5.5v2h2v-2h-2z"/>
</svg>"##;

pub const LOCK_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M18 9h-1V7a5 5 0 0 0-10 0v2H6a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-9a2 2 0 0 0-2-2zM9 7a3 3 0 0 1 6 0v2H9V7zm9 13H6v-9h12v9zm-6-2.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3z"/>
</svg>"##;

pub const EYE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M12 5C6.5 5 2.07 8.43 1 12c1.07 3.57 5.5 7 11 7s9.93-3.43 11-7c-1.07-3.57-5.5-7-11-7zm0 12c-4.14 0-7.73-2.36-8.89-5C4.27 9.36 7.86 7 12 7s7.73 2.36 8.89 5c-1.16 2.64-4.75 5-8.89 5zm0-8a3 3 0 1 0 0 6 3 3 0 0 0 0-6z"/>
</svg>"##;

pub const EYE_OFF_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M2.81 2.81L1.39 4.22l3.1 3.1C2.73 8.59 1.51 10.22 1 12c1.07 3.57 5.5 7 11 7 2.02 0 3.9-.47 5.53-1.26l2.25 2.25 1.41-1.41L2.81 2.81zM12 17c-4.14 0-7.73-2.36-8.89-5 .54-1.22 1.53-2.38 2.81-3.27l2.23 2.23A3 3 0 0 0 12 15c.39 0 .76-.08 1.1-.21l2.2 2.2C14.27 16.99 13.16 17 12 17zm9-5c-.55 1.35-1.56 2.62-2.88 3.6l-1.44-1.44C18.08 13.38 19.2 12.74 20 12c-1.16-2.64-4.75-5-8.89-5-1.02 0-2 .17-2.92.46L6.57 5.84A11.4 11.4 0 0 1 12 5c5.5 0 9.93 3.43 11 7z"/>
</svg>"##;

pub const COPY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M16 1H4a2 2 0 0 0-2 2v14h2V3h12V1zm3 4H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2zm0 16H8V7h11v14z"/>
</svg>"##;

pub const CHECK_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M9 16.2L4.8 12l-1.4 1.4L9 19 21 7l-1.4-1.4L9 16.2z"/>
</svg>"##;

pub const PLUS_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6v2z"/>
</svg>"##;

pub const SEARCH_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M15.5 14h-.79l-.28-.27A6.5 6.5 0 1 0 14 15.5l.27.28v.79l5 4.99L20.49 19l-4.99-5zm-6 0a4.5 4.5 0 1 1 0-9 4.5 4.5 0 0 1 0 9z"/>
</svg>"##;

pub const CLOSE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M18.3 5.71L12 12l6.3 6.29-1.41 1.42L10.59 13.4 4.29 19.71 2.88 18.3 9.17 12 2.88 5.71 4.29 4.29l6.3 6.3 6.3-6.3z"/>
</svg>"##;

pub const EDIT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M3 17.25V21h3.75L17.81 9.94l-3.75-3.75L3 17.25zM20.71 7.04a1 1 0 0 0 0-1.41l-2.34-2.34a1 1 0 0 0-1.41 0l-1.83 1.83 3.75 3.75 1.83-1.83z"/>
</svg>"##;

pub const TRASH_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M6 19a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z"/>
</svg>"##;

pub const HISTORY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M13 3a9 9 0 0 0-9 9H1l3.89 3.89.07.14L9 12H6a7 7 0 1 1 2.05 4.95l-1.41 1.41A9 9 0 1 0 13 3zm-1 5v5l4.28 2.54.72-1.21-3.5-2.08V8H12z"/>
</svg>"##;

pub const UPLOAD_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M5 20h14v-2H5v2zm0-10h4v6h6v-6h4l-7-7-7 7z"/>
</svg>"##;

pub const SUN_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10zm0-5h-1v3h2V2h-1zm0 17h-1v3h2v-3h-1zM4.22 5.64l-1.42-1.42L4.22 2.8 5.64 4.22 4.22 5.64zM19.78 21.19l-1.42-1.42 1.42-1.41 1.41 1.41-1.41 1.42zM2 12v-1h3v2H2v-1zm17 0v-1h3v2h-3v-1zM4.22 18.36l1.42-1.41 1.41 1.41-1.41 1.42-1.42-1.42zM18.36 5.64l1.42-1.42 1.41 1.42-1.41 1.41-1.42-1.41z"/>
</svg>"##;

pub const MOON_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M12.3 3a9 9 0 1 0 8.7 11.4 7 7 0 0 1-8.7-11.4z"/>
</svg>"##;

pub const KEY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M12.65 10A6 6 0 1 0 7 18a6 6 0 0 0 5.65-4H17v4h4v-4h2v-4H12.65zM7 14a2 2 0 1 1 0-4 2 2 0 0 1 0 4z"/>
</svg>"##;

pub const ARROW_LEFT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M20 11H7.83l5.59-5.59L12 4l-8 8 8 8 1.41-1.41L7.83 13H20v-2z"/>
</svg>"##;

pub const SPARKLE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="#000000" d="M12 2l2.2 5.8L20 10l-5.8 2.2L12 18l-2.2-5.8L4 10l5.8-2.2L12 2zm7 13l1.1 2.9L23 19l-2.9 1.1L19 23l-1.1-2.9L15 19l2.9-1.1L19 15z"/>
</svg>"##;

/// Renders the multi-tone Sekrets brand emblem preserving its native dark squircle and teal shield.
pub fn brand_emblem<'a, Message: 'a>(size: f32) -> Element<'a, Message> {
    svg(svg::Handle::from_memory(BRAND_EMBLEM_BYTES))
        .width(size)
        .height(size)
        .into()
}

/// Renders a symbolic monochrome SVG icon tinted by a theme-aware color callback.
pub fn icon<'a, Message: 'a>(
    bytes: &'static [u8],
    size: f32,
    color_fn: impl Fn(&Theme) -> Color + 'a,
) -> Element<'a, Message> {
    svg(svg::Handle::from_memory(bytes))
        .width(size)
        .height(size)
        .style(move |theme, _status| svg::Style {
            color: Some(color_fn(theme)),
        })
        .into()
}

/// Programmatically builds an anti-aliased 64x64 RGBA window icon matching the brand emblem.
pub fn window_icon() -> Option<iced::window::Icon> {
    const SIZE: u32 = 64;
    const SUB: usize = 4;

    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    let shield = build_shield_polygon();

    for py in 0..SIZE {
        for px in 0..SIZE {
            let mut acc = [0.0f32; 4];
            for sy in 0..SUB {
                for sx in 0..SUB {
                    let x = (px as f32 + (sx as f32 + 0.5) / SUB as f32) * (512.0 / SIZE as f32);
                    let y = (py as f32 + (sy as f32 + 0.5) / SUB as f32) * (512.0 / SIZE as f32);
                    let sample = sample_emblem_pixel(x, y, &shield);
                    for i in 0..4 {
                        acc[i] += sample[i];
                    }
                }
            }
            let denom = (SUB * SUB) as f32;
            rgba.push((acc[0] / denom).round().clamp(0.0, 255.0) as u8);
            rgba.push((acc[1] / denom).round().clamp(0.0, 255.0) as u8);
            rgba.push((acc[2] / denom).round().clamp(0.0, 255.0) as u8);
            rgba.push((acc[3] / denom).round().clamp(0.0, 255.0) as u8);
        }
    }

    iced::window::icon::from_rgba(rgba, SIZE, SIZE).ok()
}

fn build_shield_polygon() -> Vec<(f32, f32)> {
    let mut pts = Vec::with_capacity(40);
    pts.push((256.0, 96.0));
    pts.push((374.0, 136.0));
    pts.push((374.0, 246.0));
    // Right curve: cubic (374,246) -> (374,330) -> (320,386) -> (256,416)
    for i in 1..=16 {
        let t = i as f32 / 16.0;
        pts.push(cubic(
            (374.0, 246.0),
            (374.0, 330.0),
            (320.0, 386.0),
            (256.0, 416.0),
            t,
        ));
    }
    // Left curve: cubic (256,416) -> (192,386) -> (138,330) -> (138,246)
    for i in 1..=16 {
        let t = i as f32 / 16.0;
        pts.push(cubic(
            (256.0, 416.0),
            (192.0, 386.0),
            (138.0, 330.0),
            (138.0, 246.0),
            t,
        ));
    }
    pts.push((138.0, 136.0));
    pts
}

fn cubic(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let uu = u * u;
    let tt = t * t;
    let x = uu * u * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + tt * t * p3.0;
    let y = uu * u * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + tt * t * p3.1;
    (x, y)
}

fn rounded_box_sdf(x: f32, y: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = (x - cx).abs() - (hx - r);
    let qy = (y - cy).abs() - (hy - r);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}

fn point_to_segment_dist_sq(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let vx = b.0 - a.0;
    let vy = b.1 - a.1;
    let wx = px - a.0;
    let wy = py - a.1;
    let len_sq = vx * vx + vy * vy;
    let t = if len_sq > 0.0 {
        ((wx * vx + wy * vy) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = px - (a.0 + t * vx);
    let dy = py - (a.1 + t * vy);
    dx * dx + dy * dy
}

fn polygon_sdf(x: f32, y: f32, poly: &[(f32, f32)]) -> f32 {
    let mut min_d_sq = f32::MAX;
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        min_d_sq = min_d_sq.min(point_to_segment_dist_sq(x, y, a, b));
        let cond = (a.1 > y) != (b.1 > y);
        if cond {
            let x_int = a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1);
            if x < x_int {
                inside = !inside;
            }
        }
    }
    let dist = min_d_sq.sqrt();
    if inside {
        -dist
    } else {
        dist
    }
}

fn in_keyhole(x: f32, y: f32) -> bool {
    let dx = x - 256.0;
    let dy = y - 226.0;
    if dx * dx + dy * dy <= 30.0 * 30.0 {
        return true;
    }
    if (248.0..=324.0).contains(&y) {
        let t = (y - 248.0) / (324.0 - 248.0);
        let half_w = 14.5 + t * 7.5;
        return dx.abs() <= half_w;
    }
    false
}

fn sample_emblem_pixel(x: f32, y: f32, shield: &[(f32, f32)]) -> [f32; 4] {
    let box_d = rounded_box_sdf(x, y, 256.0, 256.0, 240.0, 240.0, 108.0);
    if box_d > 0.0 {
        return [0.0, 0.0, 0.0, 0.0];
    }

    // Background #14161B, border #2B313C
    let mut rgb = if box_d > -10.0 {
        [43.0, 49.0, 60.0]
    } else {
        [20.0, 22.0, 27.0]
    };

    let shield_d = polygon_sdf(x, y, shield);
    if shield_d <= 0.0 {
        // Blend 12% teal (#4FD6C0) interior tint
        rgb[0] = rgb[0] * 0.88 + 79.0 * 0.12;
        rgb[1] = rgb[1] * 0.88 + 214.0 * 0.12;
        rgb[2] = rgb[2] * 0.88 + 192.0 * 0.12;
    }
    if shield_d.abs() <= 12.0 || in_keyhole(x, y) {
        rgb = [79.0, 214.0, 192.0];
    }

    [rgb[0], rgb[1], rgb[2], 255.0]
}
