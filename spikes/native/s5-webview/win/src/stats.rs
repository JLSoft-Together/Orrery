#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Summary {
    pub count: usize,
    pub min: f64,
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub max: f64,
    pub mean: f64,
}

pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = p.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let lo = rank.floor() as usize;
    let hi = rank.ceil() as usize;
    if lo == hi {
        return sorted[lo];
    }
    let frac = rank - lo as f64;
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

pub fn summarize(values: &[f64]) -> Summary {
    if values.is_empty() {
        return Summary::default();
    }
    let mut s = values.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Summary {
        count: s.len(),
        min: s[0],
        p50: percentile(&s, 0.5),
        p95: percentile(&s, 0.95),
        p99: percentile(&s, 0.99),
        max: s[s.len() - 1],
        mean: s.iter().sum::<f64>() / s.len() as f64,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequenceReport {
    pub received: usize,
    pub lost: usize,
    pub out_of_order: usize,
    pub duplicates: usize,
}

pub fn check_sequence(seqs: &[u64], expected: u64) -> SequenceReport {
    let mut seen = std::collections::HashSet::new();
    let (mut dup, mut ooo) = (0, 0);
    let mut last: i64 = -1;
    for &s in seqs {
        if !seen.insert(s) {
            dup += 1;
            continue;
        }
        if (s as i64) < last {
            ooo += 1;
        } else {
            last = s as i64;
        }
    }
    let lost = (0..expected).filter(|i| !seen.contains(i)).count();
    SequenceReport { received: seqs.len(), lost, out_of_order: ooo, duplicates: dup }
}

pub fn cpu_pct(cpu_ms: f64, wall_ms: f64) -> f64 {
    if wall_ms <= 0.0 { 0.0 } else { cpu_ms / wall_ms * 100.0 }
}

pub fn returned_ratio(before_mb: f64, peak_mb: f64, after_mb: f64) -> f64 {
    let grown = peak_mb - before_mb;
    if grown <= 0.0 { 1.0 } else { ((peak_mb - after_mb) / grown).clamp(0.0, 1.0) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_interpolates() {
        let v = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(percentile(&v, 0.0), 1.0);
        assert_eq!(percentile(&v, 1.0), 4.0);
        assert!((percentile(&v, 0.5) - 2.5).abs() < 1e-9);
        assert_eq!(percentile(&[], 0.5), 0.0);
    }

    #[test]
    fn summarize_sorts_and_counts() {
        let s = summarize(&[5.0, 1.0, 3.0]);
        assert_eq!(s.count, 3);
        assert_eq!(s.min, 1.0);
        assert_eq!(s.max, 5.0);
        assert_eq!(s.p50, 3.0);
        assert_eq!(summarize(&[]), Summary::default());
    }

    #[test]
    fn sequence_reports_loss_order_dup() {
        let r = check_sequence(&[0, 1, 3, 2, 4, 4], 6);
        assert_eq!(r.received, 6);
        assert_eq!(r.lost, 1);
        assert_eq!(r.out_of_order, 1);
        assert_eq!(r.duplicates, 1);
        let ok = check_sequence(&[0, 1, 2], 3);
        assert_eq!((ok.lost, ok.out_of_order, ok.duplicates), (0, 0, 0));
    }

    #[test]
    fn cpu_and_ratio() {
        assert_eq!(cpu_pct(50.0, 1000.0), 5.0);
        assert_eq!(cpu_pct(1.0, 0.0), 0.0);
        assert!((returned_ratio(100.0, 300.0, 140.0) - 0.8).abs() < 1e-9);
        assert_eq!(returned_ratio(100.0, 90.0, 80.0), 1.0);
    }
}
