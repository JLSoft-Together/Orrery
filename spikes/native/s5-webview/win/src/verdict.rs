#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    pub pass: bool,
    pub note: String,
}

impl Verdict {
    fn new(pass: bool, note: String) -> Self {
        Self { pass, note }
    }

    pub fn label(&self) -> &'static str {
        if self.pass { "dat" } else { "khong dat" }
    }
}

pub struct ResizeMetrics {
    pub max_dev_px: i32,
    pub over_1px_pct: f64,
    pub flash_frames: usize,
    pub cpu_pct: f64,
}

pub fn s5_1(m: &ResizeMetrics) -> Verdict {
    let pass = m.flash_frames <= 1 && m.max_dev_px <= 1 && m.cpu_pct < 30.0;
    Verdict::new(
        pass,
        format!("flash {} frame, lech max {} px ({:.1}% mau > 1 px), CPU {:.1}%", m.flash_frames, m.max_dev_px, m.over_1px_pct, m.cpu_pct),
    )
}

pub fn s5_2(show_p95_ms: f64, flash_cycles: usize) -> Verdict {
    Verdict::new(show_p95_ms <= 16.0 && flash_cycles == 0, format!("show p95 {show_p95_ms:.1} ms, nhay {flash_cycles} lan"))
}

pub fn s5_3(capture_ms: f64, holes: usize, state_ok: bool) -> Verdict {
    Verdict::new(
        capture_ms <= 150.0 && holes == 0 && state_ok,
        format!("chup toi an {capture_ms:.1} ms, thung {holes} diem, trang thai khoi phuc {state_ok}"),
    )
}

pub struct PopupMetrics {
    pub open_ms: f64,
    pub freeze_ms: f64,
    pub focus_ok: bool,
    pub flicker: bool,
}

pub fn s5_5c(m: &PopupMetrics) -> Verdict {
    let pass = m.open_ms < 50.0 && m.freeze_ms < 100.0 && m.focus_ok && !m.flicker;
    Verdict::new(
        pass,
        format!("mo {:.1} ms, trang dung hinh max {:.1} ms, focus dung {}, nhay {}", m.open_ms, m.freeze_ms, m.focus_ok, m.flicker),
    )
}

pub struct BridgeMetrics {
    pub p50_ms: f64,
    pub p99_ms: f64,
    pub lost: usize,
    pub out_of_order: usize,
    pub cpu_200_pct: f64,
}

pub fn s5_8(m: &BridgeMetrics) -> Verdict {
    let pass = m.p50_ms <= 1.0 && m.p99_ms <= 5.0 && m.lost == 0 && m.out_of_order == 0 && m.cpu_200_pct < 10.0;
    Verdict::new(
        pass,
        format!(
            "p50 {:.3} ms, p99 {:.3} ms, mat {}, sai thu tu {}, CPU 200 ev/s {:.1}%",
            m.p50_ms, m.p99_ms, m.lost, m.out_of_order, m.cpu_200_pct
        ),
    )
}

pub fn s5_10(app_growth_mb: f64, returned: f64) -> Verdict {
    Verdict::new(
        app_growth_mb <= 150.0 && returned >= 0.8,
        format!("1 webview App tang {app_growth_mb:.0} MB, tra lai {:.0}% sau destroy", returned * 100.0),
    )
}

pub struct RegionMetrics {
    pub gap_native_hits: usize,
    pub gap_points: usize,
    pub web_hits: usize,
    pub web_points: usize,
    pub change_max_ms: f64,
    pub consistent: usize,
    pub cycles: usize,
}

pub fn s5_13(m: &RegionMetrics) -> Verdict {
    let pass = m.gap_native_hits == m.gap_points
        && m.web_hits == m.web_points
        && m.change_max_ms <= 16.7
        && m.consistent == m.cycles;
    Verdict::new(
        pass,
        format!(
            "gap toi native {}/{}, vung web {}/{}, doi vung max {:.2} ms, nhat quan {}/{}",
            m.gap_native_hits, m.gap_points, m.web_hits, m.web_points, m.change_max_ms, m.consistent, m.cycles
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s5_1_thresholds() {
        let ok = ResizeMetrics { max_dev_px: 1, over_1px_pct: 0.0, flash_frames: 1, cpu_pct: 29.0 };
        assert!(s5_1(&ok).pass);
        assert!(!s5_1(&ResizeMetrics { max_dev_px: 2, ..ok }).pass);
        let flash = ResizeMetrics { flash_frames: 2, ..ResizeMetrics { max_dev_px: 0, over_1px_pct: 0.0, flash_frames: 0, cpu_pct: 1.0 } };
        assert!(!s5_1(&flash).pass);
    }

    #[test]
    fn s5_2_and_s5_3() {
        assert!(s5_2(16.0, 0).pass);
        assert!(!s5_2(16.1, 0).pass);
        assert!(!s5_2(5.0, 1).pass);
        assert!(s5_3(150.0, 0, true).pass);
        assert!(!s5_3(151.0, 0, true).pass);
        assert!(!s5_3(10.0, 1, true).pass);
        assert!(!s5_3(10.0, 0, false).pass);
    }

    #[test]
    fn s5_5c_threshold_is_strict_50ms() {
        let m = PopupMetrics { open_ms: 49.9, freeze_ms: 20.0, focus_ok: true, flicker: false };
        assert!(s5_5c(&m).pass);
        assert!(!s5_5c(&PopupMetrics { open_ms: 50.0, ..m }).pass);
        assert!(!s5_5c(&PopupMetrics { focus_ok: false, ..m }).pass);
    }

    #[test]
    fn s5_8_thresholds() {
        let m = BridgeMetrics { p50_ms: 1.0, p99_ms: 5.0, lost: 0, out_of_order: 0, cpu_200_pct: 9.9 };
        assert!(s5_8(&m).pass);
        assert!(!s5_8(&BridgeMetrics { p99_ms: 5.1, ..m }).pass);
        assert!(!s5_8(&BridgeMetrics { lost: 1, ..m }).pass);
    }

    #[test]
    fn s5_10_and_s5_13() {
        assert!(s5_10(150.0, 0.8).pass);
        assert!(!s5_10(151.0, 0.9).pass);
        assert!(!s5_10(100.0, 0.79).pass);
        let r = RegionMetrics { gap_native_hits: 6, gap_points: 6, web_hits: 4, web_points: 4, change_max_ms: 1.0, consistent: 100, cycles: 100 };
        assert!(s5_13(&r).pass);
        assert!(!s5_13(&RegionMetrics { gap_native_hits: 5, ..r }).pass);
        assert!(!s5_13(&RegionMetrics { change_max_ms: 20.0, ..r }).pass);
    }

    #[test]
    fn labels() {
        assert_eq!(s5_2(1.0, 0).label(), "dat");
        assert_eq!(s5_2(100.0, 0).label(), "khong dat");
    }
}
