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
