use std::time::Duration;

pub const STAGGER_CAP_MS: u32 = 450;
pub const LIST_ENTER_MS: u32 = 220;
pub const LIST_EXIT_MS: u32 = 150;
pub const BREATHE_LOOPS: u32 = 3;
pub const SPINNER_SWEEP_DEG: f32 = 270.0;
pub const SPINNER_PERIOD_MS: u32 = 1200;
pub const BELL_BEATS: u32 = 3;
pub const BELL_AMPLITUDE_DEG: f32 = 12.0;
pub const CHECK_POP_FROM: f32 = 0.6;
pub const ZOOM_HUD_MS: u32 = 1200;

const FULL_SHIFT_PX: f32 = 8.0;
const FULL_SCALE: f32 = 0.98;
const FULL_STAGGER_MS: u32 = 28;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Full,
    Reduced,
    Off,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Full, Mode::Reduced, Mode::Off];

    pub fn parse(s: &str) -> Option<Mode> {
        match s {
            "full" => Some(Mode::Full),
            "reduced" => Some(Mode::Reduced),
            "off" => Some(Mode::Off),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Full => "full",
            Mode::Reduced => "reduced",
            Mode::Off => "off",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Token {
    Instant,
    Press,
    Fast,
    Base,
    Slow,
    Signal,
}

impl Token {
    pub const ALL: [Token; 6] = [
        Token::Instant,
        Token::Press,
        Token::Fast,
        Token::Base,
        Token::Slow,
        Token::Signal,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Token::Instant => "instant",
            Token::Press => "press",
            Token::Fast => "fast",
            Token::Base => "base",
            Token::Slow => "slow",
            Token::Signal => "signal",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ease {
    Standard,
    Enter,
    Exit,
}

impl Ease {
    pub const ALL: [Ease; 3] = [Ease::Standard, Ease::Enter, Ease::Exit];

    pub fn name(self) -> &'static str {
        match self {
            Ease::Standard => "standard",
            Ease::Enter => "enter",
            Ease::Exit => "exit",
        }
    }

    pub fn points(self) -> [f32; 4] {
        match self {
            Ease::Standard => [0.2, 0.0, 0.0, 1.0],
            Ease::Enter => [0.22, 1.0, 0.36, 1.0],
            Ease::Exit => [0.4, 0.0, 1.0, 1.0],
        }
    }

    pub fn curve(self) -> impl Fn(f32) -> f32 {
        let [a, b, c, d] = self.points();
        cubic_bezier(a, b, c, d)
    }
}

pub fn full_ms(token: Token) -> u32 {
    match token {
        Token::Instant | Token::Press => 80,
        Token::Fast => 150,
        Token::Base => 220,
        Token::Slow => 320,
        Token::Signal => 450,
    }
}

pub fn token_ms(mode: Mode, token: Token) -> u32 {
    match mode {
        Mode::Full => full_ms(token),
        Mode::Reduced => match token {
            Token::Fast => 100,
            Token::Base => 120,
            Token::Slow => 150,
            Token::Instant | Token::Press | Token::Signal => 0,
        },
        Mode::Off => 0,
    }
}

pub fn effective(stored: Option<&str>, os_reduced: bool) -> Mode {
    match stored.and_then(Mode::parse) {
        Some(mode) => mode,
        None if os_reduced => Mode::Reduced,
        None => Mode::Full,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct MotionPrefs {
    pub mode: Option<Mode>,
    pub os_reduced: bool,
}

impl MotionPrefs {
    pub fn new(mode: Option<Mode>, os_reduced: bool) -> Self {
        Self { mode, os_reduced }
    }

    pub fn from_stored(stored: Option<&str>, os_reduced: bool) -> Self {
        Self {
            mode: stored.and_then(Mode::parse),
            os_reduced,
        }
    }

    pub fn effective(&self) -> Mode {
        match self.mode {
            Some(mode) => mode,
            None if self.os_reduced => Mode::Reduced,
            None => Mode::Full,
        }
    }

    pub fn dur_ms(&self, token: Token) -> u32 {
        token_ms(self.effective(), token)
    }

    pub fn dur(&self, token: Token) -> Duration {
        Duration::from_millis(u64::from(self.dur_ms(token)))
    }

    pub fn shift(&self) -> f32 {
        match self.effective() {
            Mode::Full => FULL_SHIFT_PX,
            _ => 0.0,
        }
    }

    pub fn scale(&self) -> f32 {
        match self.effective() {
            Mode::Full => FULL_SCALE,
            _ => 1.0,
        }
    }

    pub fn stagger_ms(&self, index: u32) -> u32 {
        match self.effective() {
            Mode::Full => index.saturating_mul(FULL_STAGGER_MS).min(STAGGER_CAP_MS),
            _ => 0,
        }
    }

    pub fn animates(&self) -> bool {
        self.effective() != Mode::Off
    }

    pub fn moves(&self) -> bool {
        self.effective() == Mode::Full
    }

    pub fn is_instant(&self, token: Token) -> bool {
        self.dur_ms(token) == 0
    }

    pub fn list_enter_ms(&self) -> u32 {
        list_ms(self.effective(), LIST_ENTER_MS, Token::Base)
    }

    pub fn list_exit_ms(&self) -> u32 {
        list_ms(self.effective(), LIST_EXIT_MS, Token::Fast)
    }
}

fn list_ms(mode: Mode, full: u32, reduced_token: Token) -> u32 {
    match mode {
        Mode::Full => full,
        Mode::Reduced => token_ms(Mode::Reduced, reduced_token),
        Mode::Off => 0,
    }
}

pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> impl Fn(f32) -> f32 {
    let (x1, y1, x2, y2) = (x1 as f64, y1 as f64, x2 as f64, y2 as f64);
    let cx = 3.0 * x1;
    let bx = 3.0 * (x2 - x1) - cx;
    let ax = 1.0 - cx - bx;
    let cy = 3.0 * y1;
    let by = 3.0 * (y2 - y1) - cy;
    let ay = 1.0 - cy - by;
    move |x: f32| {
        let x = f64::from(x.clamp(0.0, 1.0));
        if x == 0.0 || x == 1.0 {
            return x as f32;
        }
        let sample_x = |t: f64| ((ax * t + bx) * t + cx) * t;
        let slope_x = |t: f64| (3.0 * ax * t + 2.0 * bx) * t + cx;
        let mut t = x;
        let mut solved = false;
        for _ in 0..8 {
            let err = sample_x(t) - x;
            if err.abs() < 1e-7 {
                solved = true;
                break;
            }
            let slope = slope_x(t);
            if slope.abs() < 1e-6 {
                break;
            }
            t -= err / slope;
        }
        if !solved {
            let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
            t = x;
            for _ in 0..40 {
                let v = sample_x(t);
                if (v - x).abs() < 1e-7 {
                    break;
                }
                if v < x {
                    lo = t;
                } else {
                    hi = t;
                }
                t = (lo + hi) / 2.0;
            }
        }
        (((ay * t + by) * t + cy) * t) as f32
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpinnerFrame {
    Rotating { angle_deg: f32, sweep_deg: f32 },
    Static,
}

pub fn spinner_frame(prefs: &MotionPrefs, elapsed_ms: u64) -> SpinnerFrame {
    if prefs.effective() != Mode::Full {
        return SpinnerFrame::Static;
    }
    let phase = (elapsed_ms % u64::from(SPINNER_PERIOD_MS)) as f32 / SPINNER_PERIOD_MS as f32;
    SpinnerFrame::Rotating {
        angle_deg: phase * 360.0,
        sweep_deg: SPINNER_SWEEP_DEG,
    }
}

pub fn bell_angle_deg(prefs: &MotionPrefs, elapsed_ms: u32) -> f32 {
    let total = full_ms(Token::Signal);
    if prefs.effective() != Mode::Full || elapsed_ms >= total {
        return 0.0;
    }
    let progress = elapsed_ms as f32 / total as f32;
    let decay = 1.0 - progress;
    BELL_AMPLITUDE_DEG * decay * (progress * BELL_BEATS as f32 * std::f32::consts::TAU).sin()
}

pub fn check_pop(prefs: &MotionPrefs, elapsed_ms: u32) -> (f32, f32) {
    let total = prefs.dur_ms(Token::Base);
    if prefs.effective() != Mode::Full || total == 0 {
        return (1.0, 1.0);
    }
    let t = (elapsed_ms as f32 / total as f32).clamp(0.0, 1.0);
    let eased = Ease::Enter.curve()(t);
    (CHECK_POP_FROM + (1.0 - CHECK_POP_FROM) * eased, eased)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const THEMES: &str = include_str!("../../../../../packages/mist-tokens/dist/themes.json");
    const TOKENS_CSS: &str = include_str!("../../../../../packages/mist-tokens/tokens.css");

    fn frame() -> Value {
        let v: Value = serde_json::from_str(THEMES).unwrap();
        v["frame"].clone()
    }

    #[test]
    fn effective_golden() {
        let cases: [(Option<&str>, bool, Mode); 12] = [
            (None, false, Mode::Full),
            (None, true, Mode::Reduced),
            (Some("full"), false, Mode::Full),
            (Some("full"), true, Mode::Full),
            (Some("reduced"), false, Mode::Reduced),
            (Some("reduced"), true, Mode::Reduced),
            (Some("off"), false, Mode::Off),
            (Some("off"), true, Mode::Off),
            (Some("bogus"), false, Mode::Full),
            (Some("bogus"), true, Mode::Reduced),
            (Some(""), true, Mode::Reduced),
            (Some("FULL"), false, Mode::Full),
        ];
        for (stored, os, want) in cases {
            assert_eq!(effective(stored, os), want, "{stored:?} {os}");
            assert_eq!(MotionPrefs::from_stored(stored, os).effective(), want, "{stored:?} {os}");
        }
    }

    #[test]
    fn app_setting_beats_os() {
        let p = MotionPrefs::new(Some(Mode::Full), true);
        assert_eq!(p.effective(), Mode::Full);
        let p = MotionPrefs::new(Some(Mode::Off), false);
        assert_eq!(p.effective(), Mode::Off);
        assert_eq!(MotionPrefs::default().effective(), Mode::Full);
    }

    #[test]
    fn token_table_matches_themes_json() {
        let motion = &frame()["motion"];
        for token in Token::ALL {
            assert_eq!(
                u64::from(full_ms(token)),
                motion[token.name()].as_u64().unwrap(),
                "{}",
                token.name()
            );
        }
        assert_eq!(u64::from(FULL_STAGGER_MS), motion["stagger"].as_u64().unwrap());
    }

    #[test]
    fn ease_table_matches_themes_json() {
        let ease = &frame()["ease"];
        for e in Ease::ALL {
            let want: Vec<f32> = ease[e.name()]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap() as f32)
                .collect();
            assert_eq!(e.points().to_vec(), want, "{}", e.name());
        }
    }

    fn css_ms(block: &str, name: &str) -> u32 {
        let key = format!("--ccm-dur-{name}: ");
        let at = block.find(&key).unwrap() + key.len();
        let end = block[at..].find("ms").unwrap();
        block[at..at + end].parse().unwrap()
    }

    #[test]
    fn reduced_and_off_match_tokens_css() {
        for (mode, marker) in [
            (Mode::Reduced, "[data-motion='reduced'] {"),
            (Mode::Off, "[data-motion='off'] {"),
        ] {
            let start = TOKENS_CSS.find(marker).unwrap();
            let block = &TOKENS_CSS[start..start + TOKENS_CSS[start..].find('}').unwrap()];
            for token in Token::ALL {
                assert_eq!(token_ms(mode, token), css_ms(block, token.name()), "{mode:?} {}", token.name());
            }
        }
    }

    #[test]
    fn durations_per_mode() {
        let full = MotionPrefs::new(Some(Mode::Full), false);
        let reduced = MotionPrefs::new(Some(Mode::Reduced), false);
        let off = MotionPrefs::new(Some(Mode::Off), false);
        assert_eq!(full.dur(Token::Base), Duration::from_millis(220));
        assert_eq!(reduced.dur(Token::Base), Duration::from_millis(120));
        assert_eq!(reduced.dur(Token::Signal), Duration::ZERO);
        assert_eq!(off.dur(Token::Slow), Duration::ZERO);
        assert_eq!((full.shift(), full.scale()), (8.0, 0.98));
        assert_eq!((reduced.shift(), reduced.scale()), (0.0, 1.0));
        assert_eq!((off.shift(), off.scale()), (0.0, 1.0));
        assert!(full.moves() && !reduced.moves() && !off.moves());
        assert!(full.animates() && reduced.animates() && !off.animates());
    }

    #[test]
    fn stagger_capped() {
        let full = MotionPrefs::new(Some(Mode::Full), false);
        assert_eq!(full.stagger_ms(0), 0);
        assert_eq!(full.stagger_ms(3), 84);
        assert_eq!(full.stagger_ms(100), STAGGER_CAP_MS);
        assert_eq!(full.stagger_ms(u32::MAX), STAGGER_CAP_MS);
        assert_eq!(MotionPrefs::new(Some(Mode::Reduced), false).stagger_ms(5), 0);
    }

    #[test]
    fn list_durations() {
        assert_eq!(MotionPrefs::new(Some(Mode::Full), false).list_enter_ms(), 220);
        assert_eq!(MotionPrefs::new(Some(Mode::Full), false).list_exit_ms(), 150);
        assert_eq!(MotionPrefs::new(Some(Mode::Reduced), false).list_enter_ms(), 120);
        assert_eq!(MotionPrefs::new(Some(Mode::Reduced), false).list_exit_ms(), 100);
        assert_eq!(MotionPrefs::new(Some(Mode::Off), false).list_enter_ms(), 0);
    }

    #[test]
    fn bezier_endpoints_and_monotonic() {
        for e in Ease::ALL {
            let f = e.curve();
            assert_eq!(f(0.0), 0.0);
            assert_eq!(f(1.0), 1.0);
            let mut prev = 0.0;
            for i in 1..=100 {
                let y = f(i as f32 / 100.0);
                assert!(y >= prev - 1e-5, "{} at {i}", e.name());
                prev = y;
            }
        }
    }

    #[test]
    fn bezier_golden_values() {
        let linear = cubic_bezier(0.0, 0.0, 1.0, 1.0);
        for i in 0..=10 {
            let x = i as f32 / 10.0;
            assert!((linear(x) - x).abs() < 1e-4);
        }
        let css_ease = cubic_bezier(0.25, 0.1, 0.25, 1.0);
        assert!((css_ease(0.5) - 0.8024).abs() < 2e-3);
        let enter = Ease::Enter.curve();
        assert!((enter(0.5) - 0.9614).abs() < 2e-3, "{}", enter(0.5));
        let standard = Ease::Standard.curve();
        assert!((standard(0.5) - 0.8024).abs() < 0.1);
    }

    #[test]
    fn spinner_off_and_reduced_are_static() {
        for mode in [Mode::Off, Mode::Reduced] {
            let p = MotionPrefs::new(Some(mode), false);
            for t in [0, 300, 1200, 99_999] {
                assert_eq!(spinner_frame(&p, t), SpinnerFrame::Static);
            }
        }
        assert_eq!(
            spinner_frame(&MotionPrefs::new(None, true), 500),
            SpinnerFrame::Static
        );
    }

    #[test]
    fn spinner_full_rotates_linear() {
        let p = MotionPrefs::new(Some(Mode::Full), false);
        let angle = |t| match spinner_frame(&p, t) {
            SpinnerFrame::Rotating { angle_deg, sweep_deg } => {
                assert_eq!(sweep_deg, 270.0);
                angle_deg
            }
            SpinnerFrame::Static => panic!("static"),
        };
        assert_eq!(angle(0), 0.0);
        assert_eq!(angle(300), 90.0);
        assert_eq!(angle(600), 180.0);
        assert_eq!(angle(1200), 0.0);
        assert_eq!(angle(1500), 90.0);
    }

    #[test]
    fn bell_and_check_pop_respect_mode() {
        let full = MotionPrefs::new(Some(Mode::Full), false);
        let reduced = MotionPrefs::new(Some(Mode::Reduced), false);
        let off = MotionPrefs::new(Some(Mode::Off), false);
        assert_eq!(bell_angle_deg(&full, 0), 0.0);
        assert_eq!(bell_angle_deg(&full, 450), 0.0);
        assert!((0..450).any(|t| bell_angle_deg(&full, t).abs() > 1.0));
        assert!((0..450).all(|t| bell_angle_deg(&full, t).abs() <= BELL_AMPLITUDE_DEG));
        for p in [reduced, off] {
            assert!((0..450).all(|t| bell_angle_deg(&p, t) == 0.0));
            assert_eq!(check_pop(&p, 0), (1.0, 1.0));
        }
        assert_eq!(check_pop(&full, 0), (0.6, 0.0));
        let end = check_pop(&full, 220);
        assert!((end.0 - 1.0).abs() < 1e-5 && (end.1 - 1.0).abs() < 1e-5);
    }
}
