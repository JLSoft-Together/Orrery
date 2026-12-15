pub const MAX_TILES: usize = 2000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    pub index: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

fn worst(row: &[f64], side: f64) -> f64 {
    let sum: f64 = row.iter().sum();
    if sum <= 0.0 || side <= 0.0 {
        return f64::INFINITY;
    }
    let (mx, mn) = row.iter().fold((0.0f64, f64::INFINITY), |(a, b), v| (a.max(*v), b.min(*v)));
    let s2 = side * side;
    ((s2 * mx) / (sum * sum)).max((sum * sum) / (s2 * mn))
}

pub fn layout(sizes: &[f64], width: f32, height: f32) -> Vec<Tile> {
    let mut items: Vec<(usize, f64)> = sizes.iter().copied().enumerate().filter(|(_, s)| s.is_finite() && *s > 0.0).collect();
    items.sort_by(|a, b| b.1.total_cmp(&a.1));
    items.truncate(MAX_TILES);
    let total: f64 = items.iter().map(|(_, s)| s).sum();
    if total <= 0.0 || width <= 0.0 || height <= 0.0 {
        return Vec::new();
    }
    let scale = f64::from(width) * f64::from(height) / total;
    let areas: Vec<(usize, f64)> = items.iter().map(|(i, s)| (*i, s * scale)).collect();
    let (mut x, mut y, mut w, mut h) = (0.0f64, 0.0f64, f64::from(width), f64::from(height));
    let mut out = Vec::with_capacity(areas.len());
    let mut start = 0;
    while start < areas.len() {
        let side = w.min(h);
        let mut end = start + 1;
        let vals = |a: usize, b: usize| areas[a..b].iter().map(|(_, v)| *v).collect::<Vec<_>>();
        while end < areas.len() && worst(&vals(start, end + 1), side) <= worst(&vals(start, end), side) {
            end += 1;
        }
        let row = &areas[start..end];
        let sum: f64 = row.iter().map(|(_, v)| v).sum();
        if w >= h {
            let cw = sum / h;
            let mut cy = y;
            for (i, a) in row {
                let ch = a / cw;
                out.push(Tile { index: *i, x: x as f32, y: cy as f32, w: cw as f32, h: ch as f32 });
                cy += ch;
            }
            x += cw;
            w -= cw;
        } else {
            let ch = sum / w;
            let mut cx = x;
            for (i, a) in row {
                let cw = a / ch;
                out.push(Tile { index: *i, x: cx as f32, y: y as f32, w: cw as f32, h: ch as f32 });
                cx += cw;
            }
            y += ch;
            h -= ch;
        }
        start = end;
    }
    out
}

pub fn hit(tiles: &[Tile], x: f32, y: f32) -> Option<usize> {
    tiles.iter().find(|t| x >= t.x && x < t.x + t.w && y >= t.y && y < t.y + t.h).map(|t| t.index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_cover_the_area_in_proportion() {
        let tiles = layout(&[6.0, 6.0, 4.0, 3.0, 2.0, 2.0, 1.0, 0.0, -1.0], 600.0, 400.0);
        assert_eq!(tiles.len(), 7);
        let area: f32 = tiles.iter().map(|t| t.w * t.h).sum();
        assert!((area - 240_000.0).abs() < 1.0);
        let big = tiles.iter().find(|t| t.index == 0).unwrap();
        assert!((big.w * big.h - 60_000.0).abs() < 1.0);
        for t in &tiles {
            assert!(t.x >= -0.01 && t.y >= -0.01 && t.x + t.w <= 600.01 && t.y + t.h <= 400.01);
        }
        assert_eq!(hit(&tiles, big.x + 1.0, big.y + 1.0), Some(0));
        assert_eq!(hit(&tiles, 601.0, 1.0), None);
    }

    #[test]
    fn empty_or_degenerate_input_gives_nothing_and_caps_at_max() {
        assert!(layout(&[], 10.0, 10.0).is_empty());
        assert!(layout(&[1.0], 0.0, 10.0).is_empty());
        assert_eq!(layout(&vec![1.0; MAX_TILES + 10], 100.0, 100.0).len(), MAX_TILES);
    }
}
