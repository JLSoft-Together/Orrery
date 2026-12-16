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
#[path = "motion_tests.rs"]
mod tests;
