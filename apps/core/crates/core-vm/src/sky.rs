pub const TWINKLE_OPACITY: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Star {
    pub x: f32,
    pub y: f32,
    pub rgb: [u8; 3],
    pub core_alpha: f32,
    pub core_r: f32,
    pub halo: Option<(f32, f32)>,
    pub end_r: f32,
}

impl Star {
    pub fn alpha_at(&self, r: f32) -> f32 {
        if r <= self.core_r {
            return self.core_alpha;
        }
        if r >= self.end_r {
            return 0.0;
        }
        match self.halo {
            Some((ha, hr)) if r <= hr => lerp(self.core_alpha, ha, (r - self.core_r) / (hr - self.core_r)),
            Some((ha, hr)) => lerp(ha, 0.0, (r - hr) / (self.end_r - hr)),
            None => lerp(self.core_alpha, 0.0, (r - self.core_r) / (self.end_r - self.core_r)),
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub name: &'static str,
    pub tile_w: u32,
    pub tile_h: u32,
    pub opacity: f32,
    pub stars: &'static [Star],
}

const WHITE: [u8; 3] = [255, 255, 255];
const BLUE: [u8; 3] = [190, 210, 255];
const BLUE2: [u8; 3] = [205, 222, 255];
const BLUE3: [u8; 3] = [200, 218, 255];
const GOLD: [u8; 3] = [255, 238, 200];
const GOLD2: [u8; 3] = [255, 236, 196];

const fn dot(x: f32, y: f32, rgb: [u8; 3], a: f32, core_r: f32, end_r: f32) -> Star {
    Star { x, y, rgb, core_alpha: a, core_r, halo: None, end_r }
}

const fn halo(x: f32, y: f32, rgb: [u8; 3], core: (f32, f32), halo: (f32, f32), end_r: f32) -> Star {
    Star { x, y, rgb, core_alpha: core.0, core_r: core.1, halo: Some(halo), end_r }
}

pub const SKY_A: [Star; 7] = [
    dot(23.0, 41.0, WHITE, 0.85, 0.7, 1.4),
    dot(97.0, 188.0, BLUE, 0.7, 0.6, 1.3),
    dot(151.0, 63.0, WHITE, 0.6, 0.6, 1.3),
    dot(214.0, 132.0, GOLD, 0.75, 0.7, 1.4),
    dot(260.0, 22.0, WHITE, 0.65, 0.6, 1.3),
    dot(58.0, 236.0, BLUE, 0.6, 0.6, 1.3),
    dot(188.0, 244.0, WHITE, 0.8, 0.7, 1.4),
];

pub const SKY_B: [Star; 5] = [
    dot(17.0, 23.0, WHITE, 0.5, 0.5, 1.2),
    dot(81.0, 67.0, GOLD, 0.48, 0.5, 1.2),
    dot(49.0, 96.0, WHITE, 0.42, 0.5, 1.2),
    dot(108.0, 12.0, BLUE, 0.45, 0.5, 1.2),
    dot(66.0, 41.0, WHITE, 0.4, 0.5, 1.2),
];

pub const SKY_TWINKLE: [Star; 7] = [
    halo(92.0, 71.0, WHITE, (1.0, 1.8), (0.35, 3.0), 6.5),
    halo(301.0, 238.0, BLUE2, (1.0, 2.0), (0.32, 3.2), 7.0),
    halo(224.0, 34.0, GOLD2, (0.95, 1.5), (0.28, 2.6), 5.5),
    halo(40.0, 281.0, WHITE, (0.95, 1.3), (0.22, 2.2), 4.5),
    dot(172.0, 163.0, BLUE3, 0.95, 1.2, 3.4),
    dot(348.0, 110.0, WHITE, 0.9, 1.1, 3.2),
    dot(260.0, 316.0, GOLD, 0.9, 1.1, 3.2),
];

pub const GALAXY_LAYERS: [Layer; 3] = [
    Layer { name: "sky-a", tile_w: 280, tile_h: 260, opacity: 1.0, stars: &SKY_A },
    Layer { name: "sky-b", tile_w: 120, tile_h: 110, opacity: 1.0, stars: &SKY_B },
    Layer { name: "twinkle", tile_w: 380, tile_h: 340, opacity: TWINKLE_OPACITY, stars: &SKY_TWINKLE },
];

pub fn layers(stars_on: bool, dark: bool) -> &'static [Layer] {
    if stars_on && dark {
        &GALAXY_LAYERS
    } else {
        &[]
    }
}

pub fn tile_grid(width_px: u32, height_px: u32, layer: &Layer, scale: u32) -> (u32, u32) {
    let tw = (layer.tile_w * scale.max(1)).max(1);
    let th = (layer.tile_h * scale.max(1)).max(1);
    (width_px.div_ceil(tw), height_px.div_ceil(th))
}

pub fn quad_count(width_px: u32, height_px: u32, scale: u32) -> u32 {
    GALAXY_LAYERS
        .iter()
        .map(|l| {
            let (c, r) = tile_grid(width_px, height_px, l, scale);
            c * r
        })
        .sum()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn wrap_delta(d: f32, size: f32) -> f32 {
    let m = d.rem_euclid(size);
    if m > size / 2.0 { m - size } else { m }
}

pub fn rasterize(layer: &Layer, scale: u32) -> Tile {
    let s = scale.max(1);
    let (w, h) = (layer.tile_w * s, layer.tile_h * s);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for py in 0..h {
        for px in 0..w {
            let cx = (px as f32 + 0.5) / s as f32;
            let cy = (py as f32 + 0.5) / s as f32;
            let (mut r, mut g, mut b, mut a) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for star in layer.stars {
                let dx = wrap_delta(cx - star.x, layer.tile_w as f32);
                let dy = wrap_delta(cy - star.y, layer.tile_h as f32);
                let sa = star.alpha_at((dx * dx + dy * dy).sqrt()) * layer.opacity;
                if sa <= 0.0 {
                    continue;
                }
                let keep = 1.0 - sa;
                r = r * keep + f32::from(star.rgb[0]) / 255.0 * sa;
                g = g * keep + f32::from(star.rgb[1]) / 255.0 * sa;
                b = b * keep + f32::from(star.rgb[2]) / 255.0 * sa;
                a = a * keep + sa;
            }
            if a > 0.0 {
                let i = ((py * w + px) * 4) as usize;
                rgba[i] = (r / a * 255.0).round().clamp(0.0, 255.0) as u8;
                rgba[i + 1] = (g / a * 255.0).round().clamp(0.0, 255.0) as u8;
                rgba[i + 2] = (b / a * 255.0).round().clamp(0.0, 255.0) as u8;
                rgba[i + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    Tile { width: w, height: h, rgba }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PALETTES: &str = include_str!("../../../../../packages/mist-tokens/palettes.css");

    fn split_top(s: &str) -> Vec<&str> {
        let (mut out, mut depth, mut from) = (Vec::new(), 0i32, 0usize);
        for (i, c) in s.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(s[from..i].trim());
                    from = i + 1;
                }
                _ => {}
            }
        }
        out.push(s[from..].trim());
        out
    }

    fn px(s: &str) -> f32 {
        s.trim().trim_end_matches("px").parse().unwrap()
    }

    fn parse_stars(block: &str, key: &str, next_key: &str) -> Vec<Star> {
        let from = block.find(key).unwrap() + key.len();
        let body = &block[from..from + block[from..].find(next_key).unwrap()];
        let mut stars = Vec::new();
        for line in body.lines().filter(|l| l.contains("radial-gradient")) {
            let inner = line.trim().trim_end_matches([',', ';']);
            let inner = inner.strip_prefix("radial-gradient(").unwrap().strip_suffix(')').unwrap();
            let parts = split_top(inner);
            let at: Vec<&str> = parts[0].strip_prefix("circle at ").unwrap().split(' ').collect();
            let (x, y) = (px(at[0]), px(at[1]));
            let mut rgb = [0u8; 3];
            let mut stops: Vec<(f32, f32)> = Vec::new();
            for stop in &parts[1..] {
                let radius = px(stop.rsplit(' ').next().unwrap());
                if let Some(c) = stop.strip_prefix("rgb(") {
                    let c = &c[..c.find(')').unwrap()];
                    let (col, alpha) = c.split_once(" / ").unwrap();
                    let n: Vec<u8> = col.split(' ').map(|v| v.parse().unwrap()).collect();
                    if stops.is_empty() {
                        rgb = [n[0], n[1], n[2]];
                    }
                    stops.push((alpha.parse().unwrap(), radius));
                } else {
                    stops.push((0.0, radius));
                }
            }
            let core_alpha = stops[0].0;
            let core_r = stops[0].1;
            let (halo, end_r) = match stops.len() {
                2 => (None, stops[1].1),
                3 => (Some((stops[1].0, stops[1].1)), stops[2].1),
                n => panic!("stops {n}"),
            };
            stars.push(Star { x, y, rgb, core_alpha, core_r, halo, end_r });
        }
        stars
    }

    fn galaxy_dark_block() -> String {
        let css = PALETTES.replace("\r\n", "\n");
        let marker = "[data-next-theme='galaxy'].dark {";
        let start = css.find(marker).unwrap();
        let end = css[start..].find("\n}\n").unwrap();
        css[start..start + end].to_string()
    }

    #[test]
    fn data_matches_palettes_css() {
        let block = &galaxy_dark_block();
        let sky = parse_stars(block, "--ccm-sky:", "--ccm-sky-size:");
        assert_eq!(sky.len(), 12);
        assert_eq!(&sky[..7], &SKY_A[..]);
        assert_eq!(&sky[7..], &SKY_B[..]);
        let twinkle = parse_stars(block, "--ccm-sky-twinkle:", "--ccm-sky-twinkle-size:");
        assert_eq!(twinkle, SKY_TWINKLE.to_vec());
    }

    #[test]
    fn tile_sizes_match_palettes_css() {
        let block = &galaxy_dark_block();
        assert!(block.contains("280px 260px, 280px 260px, 280px 260px, 280px 260px, 280px 260px, 280px 260px, 280px 260px,"));
        assert!(block.contains("120px 110px, 120px 110px, 120px 110px, 120px 110px, 120px 110px;"));
        assert!(block.contains("--ccm-sky-twinkle-size: 380px 340px;"));
        let dims: Vec<(u32, u32)> = GALAXY_LAYERS.iter().map(|l| (l.tile_w, l.tile_h)).collect();
        assert_eq!(dims, vec![(280, 260), (120, 110), (380, 340)]);
    }

    #[test]
    fn stars_inside_tiles() {
        for l in GALAXY_LAYERS {
            for s in l.stars {
                assert!(s.x < l.tile_w as f32 && s.y < l.tile_h as f32, "{}", l.name);
            }
        }
    }

    #[test]
    fn layers_gate() {
        assert_eq!(layers(true, true).len(), 3);
        assert!(layers(false, true).is_empty());
        assert!(layers(true, false).is_empty());
    }

    #[test]
    fn quad_count_4k() {
        let a = GALAXY_LAYERS[0];
        assert_eq!(tile_grid(3840, 2160, &a, 1), (14, 9));
        assert_eq!(quad_count(3840, 2160, 1), 14 * 9 + 32 * 20 + 11 * 7);
    }

    #[test]
    fn alpha_profile() {
        let t = SKY_TWINKLE[0];
        assert_eq!(t.alpha_at(0.0), 1.0);
        assert_eq!(t.alpha_at(1.8), 1.0);
        assert!((t.alpha_at(3.0) - 0.35).abs() < 1e-6);
        assert_eq!(t.alpha_at(6.5), 0.0);
        let d = SKY_A[0];
        assert_eq!(d.alpha_at(0.7), 0.85);
        assert!((d.alpha_at(1.05) - 0.425).abs() < 1e-5);
        assert_eq!(d.alpha_at(2.0), 0.0);
    }

    #[test]
    fn rasterize_sizes_and_peak() {
        let l = GALAXY_LAYERS[1];
        let t1 = rasterize(&l, 1);
        let t2 = rasterize(&l, 2);
        assert_eq!((t1.width, t1.height), (120, 110));
        assert_eq!((t2.width, t2.height), (240, 220));
        assert_eq!(t1.rgba.len(), 120 * 110 * 4);
        let max = t1.rgba.chunks(4).map(|p| p[3]).max().unwrap();
        assert!((60..=130).contains(&max), "{max}");
        let lit = t1.rgba.chunks(4).filter(|p| p[3] > 0).count();
        assert!(lit > 5 && lit < 120, "{lit}");
    }

    #[test]
    fn twinkle_opacity_applied() {
        let t = rasterize(&GALAXY_LAYERS[2], 1);
        let max = t.rgba.chunks(4).map(|p| p[3]).max().unwrap();
        assert!(max <= (255.0 * TWINKLE_OPACITY).round() as u8 + 1, "{max}");
        assert!(max >= 140, "{max}");
    }

    #[test]
    fn rasterize_wraps_edges() {
        static STAR: [Star; 1] = [dot(0.0, 0.0, WHITE, 1.0, 1.0, 2.0)];
        let layer = Layer { name: "t", tile_w: 8, tile_h: 8, opacity: 1.0, stars: &STAR };
        let t = rasterize(&layer, 1);
        let px = |x: usize, y: usize| t.rgba[(y * 8 + x) * 4 + 3];
        assert!(px(0, 0) > 0 && px(7, 0) > 0 && px(0, 7) > 0 && px(7, 7) > 0);
        assert_eq!(px(4, 4), 0);
    }
}
