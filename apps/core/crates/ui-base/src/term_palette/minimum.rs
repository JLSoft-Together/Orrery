use super::rgba::Rgba8;

fn mix(from: Rgba8, to: u8, t: f64) -> Rgba8 {
    let m = |a: u8| (a as f64 + (to as f64 - a as f64) * t + 0.5).floor().clamp(0.0, 255.0) as u8;
    Rgba8 { r: m(from.r), g: m(from.g), b: m(from.b), a: from.a }
}

fn toward(fg: Rgba8, bg: Rgba8, target: u8, min: f64) -> Rgba8 {
    if mix(fg, target, 1.0).contrast_with(bg) < min {
        return mix(fg, target, 1.0);
    }
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    for _ in 0..12 {
        let mid = (lo + hi) / 2.0;
        if mix(fg, target, mid).contrast_with(bg) >= min {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    mix(fg, target, hi)
}

pub fn minimum_contrast(fg: Rgba8, bg: Rgba8, min: f64) -> Rgba8 {
    if fg.contrast_with(bg) >= min {
        return fg;
    }
    let bg_dark = bg.opaque().contrast_with(Rgba8::rgb(0, 0, 0)) < bg.opaque().contrast_with(Rgba8::rgb(255, 255, 255));
    let order: [u8; 2] = if bg_dark { [255, 0] } else { [0, 255] };
    let first = toward(fg, bg, order[0], min);
    if first.contrast_with(bg) >= min {
        return first;
    }
    let second = toward(fg, bg, order[1], min);
    if second.contrast_with(bg) > first.contrast_with(bg) {
        second
    } else {
        first
    }
}
