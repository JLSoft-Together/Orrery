#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NiceScale {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

pub fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn nice_num(range: f64, round: bool) -> f64 {
    let exp = range.log10().floor();
    let frac = range / 10f64.powf(exp);
    let nice = if round {
        match frac {
            f if f < 1.5 => 1.0,
            f if f < 3.0 => 2.0,
            f if f < 7.0 => 5.0,
            _ => 10.0,
        }
    } else {
        match frac {
            f if f <= 1.0 => 1.0,
            f if f <= 2.0 => 2.0,
            f if f <= 5.0 => 5.0,
            _ => 10.0,
        }
    };
    nice * 10f64.powf(exp)
}

pub fn nice_scale(min: f64, max: f64, target: usize) -> NiceScale {
    let (mut lo, mut hi) = if min <= max { (min, max) } else { (max, min) };
    if !lo.is_finite() || !hi.is_finite() {
        return NiceScale { min: 0.0, max: 1.0, step: 0.2 };
    }
    if (hi - lo).abs() < f64::EPSILON {
        let pad = if lo == 0.0 { 1.0 } else { lo.abs() * 0.1 };
        lo -= pad;
        hi += pad;
    }
    let target = target.max(2) as f64;
    let range = nice_num(hi - lo, false);
    let step = nice_num(range / (target - 1.0), true);
    NiceScale { min: (lo / step).floor() * step, max: (hi / step).ceil() * step, step }
}

pub fn tick_values(s: &NiceScale) -> Vec<f64> {
    let n = ((s.max - s.min) / s.step).round() as usize;
    (0..=n).map(|i| r2(s.min + s.step * i as f64)).collect()
}

fn decimals(step: f64) -> usize {
    let mut d = 0;
    let mut s = step.abs();
    while d < 4 && (s - s.round()).abs() > 1e-9 {
        s *= 10.0;
        d += 1;
    }
    d
}

pub fn format_value(v: f64, step: f64) -> String {
    let a = v.abs();
    if a >= 1_000_000.0 {
        return trim(format!("{:.1}", v / 1_000_000.0), "M");
    }
    if a >= 10_000.0 {
        return trim(format!("{:.1}", v / 1_000.0), "K");
    }
    format!("{:.*}", decimals(step), v)
}

fn trim(s: String, unit: &str) -> String {
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    format!("{s}{unit}")
}

pub fn downsample(values: &[f64], max_points: usize) -> Vec<usize> {
    let n = values.len();
    if max_points < 4 || n <= max_points {
        return (0..n).collect();
    }
    let buckets = (max_points - 2) / 2;
    let mut out = vec![0];
    let inner = n - 2;
    for b in 0..buckets {
        let lo = 1 + inner * b / buckets;
        let hi = 1 + inner * (b + 1) / buckets;
        if lo >= hi {
            continue;
        }
        let (mut imin, mut imax) = (lo, lo);
        for i in lo..hi {
            if values[i] < values[imin] {
                imin = i;
            }
            if values[i] > values[imax] {
                imax = i;
            }
        }
        let (a, b2) = if imin < imax { (imin, imax) } else { (imax, imin) };
        out.push(a);
        if b2 != a {
            out.push(b2);
        }
    }
    out.push(n - 1);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nice_scale_rounds_outward() {
        let s = nice_scale(0.0, 97.0, 5);
        assert_eq!((s.min, s.max, s.step), (0.0, 100.0, 20.0));
        assert_eq!(tick_values(&s), vec![0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);
        let s = nice_scale(-3.0, 7.0, 5);
        assert!(s.min <= -3.0 && s.max >= 7.0);
    }

    #[test]
    fn flat_series_still_has_range() {
        let s = nice_scale(5.0, 5.0, 4);
        assert!(s.max > s.min);
        let z = nice_scale(0.0, 0.0, 4);
        assert!(z.max > z.min);
        assert_eq!(nice_scale(f64::NAN, 1.0, 4).max, 1.0);
    }

    #[test]
    fn format_uses_step_decimals_and_units() {
        assert_eq!(format_value(0.5, 0.5), "0.5");
        assert_eq!(format_value(20.0, 20.0), "20");
        assert_eq!(format_value(1_500_000.0, 500_000.0), "1.5M");
        assert_eq!(format_value(12_000.0, 2_000.0), "12K");
    }

    #[test]
    fn downsample_keeps_ends_and_extremes() {
        let mut v: Vec<f64> = (0..10_000).map(|i| (i % 7) as f64).collect();
        v[4321] = 999.0;
        v[7777] = -999.0;
        let idx = downsample(&v, 200);
        assert!(idx.len() <= 200);
        assert_eq!(idx[0], 0);
        assert_eq!(*idx.last().unwrap(), 9999);
        assert!(idx.contains(&4321) && idx.contains(&7777));
        assert!(idx.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(downsample(&v[..10], 200).len(), 10);
    }
}
