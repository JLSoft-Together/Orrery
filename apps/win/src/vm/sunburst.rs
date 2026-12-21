use std::f32::consts::TAU;

pub const MIN_ANGLE: f32 = 0.012;
pub const HOLE: f32 = 0.22;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wedge {
    pub ring: usize,
    pub a0: f32,
    pub a1: f32,
}

impl Wedge {
    pub fn span(&self) -> f32 {
        self.a1 - self.a0
    }
}

pub fn spread(sizes: &[f64], total: f64, a0: f32, a1: f32, ring: usize) -> Vec<(usize, Wedge)> {
    if total <= 0.0 || a1 <= a0 {
        return Vec::new();
    }
    let span = f64::from(a1 - a0);
    let mut at = f64::from(a0);
    let mut out = Vec::new();
    for (i, s) in sizes.iter().enumerate() {
        if !s.is_finite() || *s <= 0.0 {
            continue;
        }
        let w = (span * s / total).min(f64::from(a1) - at);
        if w <= 0.0 {
            break;
        }
        if w as f32 >= MIN_ANGLE {
            out.push((i, Wedge { ring, a0: at as f32, a1: (at + w) as f32 }));
        }
        at += w;
    }
    out
}

pub fn root_ring(sizes: &[f64]) -> Vec<(usize, Wedge)> {
    let total: f64 = sizes.iter().filter(|s| s.is_finite() && **s > 0.0).sum();
    spread(sizes, total, 0.0, TAU, 0)
}

pub fn child_ring(parent: &Wedge, parent_size: f64, sizes: &[f64]) -> Vec<(usize, Wedge)> {
    let sum: f64 = sizes.iter().filter(|s| s.is_finite() && **s > 0.0).sum();
    spread(sizes, parent_size.max(sum), parent.a0, parent.a1, parent.ring + 1)
}

pub fn ring_bounds(ring: usize, rings: usize) -> (f32, f32) {
    let w = (1.0 - HOLE) / rings.max(1) as f32;
    (HOLE + w * ring as f32, HOLE + w * (ring as f32 + 1.0))
}

pub fn hit(wedges: &[Wedge], rings: usize, dx: f32, dy: f32) -> Option<usize> {
    let r = (dx * dx + dy * dy).sqrt();
    if r > 1.0 || r < HOLE || rings == 0 {
        return None;
    }
    let ring = (((r - HOLE) / ((1.0 - HOLE) / rings as f32)) as usize).min(rings - 1);
    let mut ang = dx.atan2(-dy);
    if ang < 0.0 {
        ang += TAU;
    }
    wedges.iter().position(|w| w.ring == ring && ang >= w.a0 && ang < w.a1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_ring_splits_the_circle_in_proportion() {
        let w = root_ring(&[50.0, 30.0, 20.0, 0.0]);
        assert_eq!(w.len(), 3);
        assert!((w[0].1.span() - TAU * 0.5).abs() < 1e-4);
        assert!((w[2].1.a1 - TAU).abs() < 1e-4);
        assert!(root_ring(&[0.0, -1.0]).is_empty());
    }

    #[test]
    fn child_ring_stays_inside_the_parent_and_drops_slivers() {
        let parent = Wedge { ring: 0, a0: 1.0, a1: 2.0 };
        let kids = child_ring(&parent, 100.0, &[60.0, 30.0, 0.1]);
        assert_eq!(kids.len(), 2);
        assert!(kids.iter().all(|(_, w)| w.ring == 1 && w.a0 >= 1.0 && w.a1 <= 2.0));
        assert!((kids[0].1.span() - 0.6).abs() < 1e-4);
        let over = child_ring(&parent, 10.0, &[60.0, 30.0]);
        assert!((over[1].1.a1 - 2.0).abs() < 1e-4);
    }

    #[test]
    fn hit_maps_a_point_to_ring_and_angle() {
        let w: Vec<Wedge> = root_ring(&[1.0, 1.0]).into_iter().map(|(_, w)| w).collect();
        let (lo, hi) = ring_bounds(0, 1);
        let r = (lo + hi) / 2.0;
        assert_eq!(hit(&w, 1, r, 0.0), Some(0));
        assert_eq!(hit(&w, 1, -r, 0.0), Some(1));
        assert_eq!(hit(&w, 1, 0.0, 0.0), None);
        assert_eq!(hit(&w, 1, 1.2, 0.0), None);
    }
}
