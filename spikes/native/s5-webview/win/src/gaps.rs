#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GapReport {
    pub frames: usize,
    pub max_ms: f64,
    pub over: usize,
}

pub fn gaps_ms(stamps_ms: &[f64]) -> Vec<f64> {
    stamps_ms.windows(2).map(|w| w[1] - w[0]).collect()
}

pub fn gap_report(stamps_ms: &[f64], limit_ms: f64) -> GapReport {
    let g = gaps_ms(stamps_ms);
    GapReport {
        frames: stamps_ms.len(),
        max_ms: g.iter().cloned().fold(0.0, f64::max),
        over: g.iter().filter(|&&x| x > limit_ms).count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_and_report() {
        let t = [0.0, 16.0, 33.0, 80.0, 96.0];
        assert_eq!(gaps_ms(&t), vec![16.0, 17.0, 47.0, 16.0]);
        let r = gap_report(&t, 25.0);
        assert_eq!(r.frames, 5);
        assert_eq!(r.over, 1);
        assert_eq!(r.max_ms, 47.0);
        assert_eq!(gap_report(&[], 25.0), GapReport::default());
    }
}
