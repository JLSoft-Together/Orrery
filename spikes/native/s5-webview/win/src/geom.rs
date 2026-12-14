#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f64 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }

    pub fn is_empty(&self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }

    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x && px < self.right() && py >= self.y && py < self.bottom()
    }

    pub fn intersects(&self, o: &Rect) -> bool {
        !self.is_empty()
            && !o.is_empty()
            && self.x < o.right()
            && o.x < self.right()
            && self.y < o.bottom()
            && o.y < self.bottom()
    }

    pub fn center(&self) -> (f64, f64) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    pub fn offset(&self, dx: f64, dy: f64) -> Rect {
        Rect::new(self.x + dx, self.y + dy, self.w, self.h)
    }

    pub fn to_physical(&self, scale: f64) -> IRect {
        let l = (self.x * scale).round() as i32;
        let t = (self.y * scale).round() as i32;
        let r = (self.right() * scale).round() as i32;
        let b = (self.bottom() * scale).round() as i32;
        IRect { l, t, r, b }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IRect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl IRect {
    pub fn w(&self) -> i32 {
        self.r - self.l
    }

    pub fn h(&self) -> i32 {
        self.b - self.t
    }

    pub fn max_deviation(&self, o: &IRect) -> i32 {
        [self.l - o.l, self.t - o.t, self.r - o.r, self.b - o.b].iter().map(|d| d.abs()).max().unwrap_or(0)
    }
}

pub fn covered(web: &Rect, overlays: &[Rect]) -> bool {
    overlays.iter().any(|o| web.intersects(o))
}

pub fn hit_any(px: f64, py: f64, rects: &[Rect]) -> bool {
    rects.iter().any(|r| r.contains(px, py))
}

pub struct Panes {
    pub web: Vec<Rect>,
    pub native: Vec<Rect>,
}

pub fn split_panes(width: f64, height: f64, gap: f64, splitter: f64) -> Panes {
    let left_w = (splitter - gap / 2.0).max(0.0);
    let right_x = splitter + gap / 2.0;
    let right_w = (width - right_x).max(0.0);
    let half = ((height - gap) / 2.0).max(0.0);
    Panes {
        web: vec![
            Rect::new(0.0, 0.0, left_w, height),
            Rect::new(right_x, 0.0, right_w, half),
            Rect::new(right_x, half + gap, right_w, half),
        ],
        native: vec![Rect::new(left_w, 0.0, gap, height), Rect::new(right_x, half, right_w, gap)],
    }
}

pub fn bounding(rects: &[Rect]) -> Rect {
    let mut it = rects.iter().filter(|r| !r.is_empty());
    let Some(first) = it.next() else { return Rect::default() };
    let (mut l, mut t, mut r, mut b) = (first.x, first.y, first.right(), first.bottom());
    for q in it {
        l = l.min(q.x);
        t = t.min(q.y);
        r = r.max(q.right());
        b = b.max(q.bottom());
    }
    Rect::new(l, t, r - l, b - t)
}

pub fn sine_size(base: (f64, f64), amp: (f64, f64), t_s: f64, period_s: f64) -> (f64, f64) {
    let ph = (t_s / period_s * std::f64::consts::TAU).sin();
    (base.0 + amp.0 * ph, base.1 + amp.1 * ph)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersects_and_covered() {
        let web = Rect::new(0.0, 0.0, 100.0, 100.0);
        assert!(covered(&web, &[Rect::new(90.0, 90.0, 50.0, 50.0)]));
        assert!(!covered(&web, &[Rect::new(100.0, 0.0, 50.0, 50.0)]));
        assert!(!covered(&web, &[]));
        assert!(!web.intersects(&Rect::new(10.0, 10.0, 0.0, 5.0)));
    }

    #[test]
    fn physical_rounding_is_stable() {
        let r = Rect::new(10.4, 20.5, 100.2, 50.0);
        let p = r.to_physical(1.5);
        assert_eq!(p, IRect { l: 16, t: 31, r: 166, b: 106 });
        assert_eq!(p.w(), 150);
        assert_eq!(p.max_deviation(&IRect { l: 16, t: 30, r: 167, b: 106 }), 1);
    }

    #[test]
    fn split_panes_tile_without_overlap() {
        let p = split_panes(1000.0, 600.0, 10.0, 400.0);
        for (i, a) in p.web.iter().enumerate() {
            for b in p.web.iter().skip(i + 1) {
                assert!(!a.intersects(b));
            }
            for n in &p.native {
                assert!(!a.intersects(n));
            }
        }
        assert!(!hit_any(395.0, 300.0, &p.web));
        assert!(hit_any(395.0, 300.0, &p.native));
        assert!(hit_any(200.0, 300.0, &p.web));
    }

    #[test]
    fn split_panes_clamp_at_extremes() {
        let p = split_panes(100.0, 100.0, 10.0, 2.0);
        assert_eq!(p.web[0].w, 0.0);
        let q = split_panes(100.0, 100.0, 10.0, 500.0);
        assert_eq!(q.web[1].w, 0.0);
    }

    #[test]
    fn bounding_skips_empty() {
        let b = bounding(&[Rect::new(10.0, 10.0, 10.0, 10.0), Rect::new(0.0, 0.0, 0.0, 0.0), Rect::new(30.0, 5.0, 10.0, 10.0)]);
        assert_eq!(b, Rect::new(10.0, 5.0, 30.0, 15.0));
        assert_eq!(bounding(&[]), Rect::default());
    }

    #[test]
    fn sine_size_oscillates_around_base() {
        let (w0, _) = sine_size((1000.0, 700.0), (200.0, 100.0), 0.0, 2.0);
        let (w1, h1) = sine_size((1000.0, 700.0), (200.0, 100.0), 0.5, 2.0);
        assert!((w0 - 1000.0).abs() < 1e-9);
        assert!((w1 - 1200.0).abs() < 1e-6 && (h1 - 800.0).abs() < 1e-6);
    }
}

#[cfg(test)]
mod dpi_tests {
    use super::*;

    #[test]
    fn adjacent_rects_never_gap_or_overlap_at_any_scale() {
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 3.0] {
            for splitter in [123.3, 400.0, 517.7, 800.1] {
                let p = split_panes(1357.0, 811.0, 10.0, splitter);
                let a = p.web[0].to_physical(scale);
                let n = p.native[0].to_physical(scale);
                let b = p.web[1].to_physical(scale);
                assert_eq!(a.r, n.l, "scale {scale} splitter {splitter}");
                assert_eq!(n.r, b.l, "scale {scale} splitter {splitter}");
                let top = p.web[1].to_physical(scale);
                let mid = p.native[1].to_physical(scale);
                let bot = p.web[2].to_physical(scale);
                assert_eq!(top.b, mid.t);
                assert_eq!(mid.b, bot.t);
            }
        }
    }
}
