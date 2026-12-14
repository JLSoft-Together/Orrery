mod support;
use serde_json::Value;
use support::*;
use ui_base::theme::contrast::contrast_report;
use ui_base::theme::mau::*;
use ui_base::theme::resolve::{db, random_tokens};
use ui_base::theme::random::RandomPaletteState;
use ui_base::theme::Scheme;

fn scheme(s: &Value) -> Scheme {
    Scheme::parse(s.as_str().unwrap()).unwrap()
}

#[test]
fn theme_mau_rng_matches_web() {
    let g = golden("mau");
    for case in g["rng"].as_array().unwrap() {
        let mut r = mau_rng(case["seed"].as_u64().unwrap() as u32);
        for want in case["seq"].as_array().unwrap() {
            assert!((r.next_f64() - want.as_f64().unwrap()).abs() < 1e-12);
        }
    }
}

#[test]
fn theme_mau_primitives_match_web() {
    let g = golden("mau");
    let allowed: Vec<u32> = g["allowed"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
    assert_eq!(mau_allowed_hues(), allowed);
    for row in g["oklch"].as_array().unwrap() {
        let r: Vec<f64> = row.as_array().unwrap()[..3].iter().map(|v| v.as_f64().unwrap()).collect();
        assert!(close(&mau_oklch_to_hex(r[0], r[1], r[2]), row[3].as_str().unwrap()), "{row}");
    }
    let m = &g["mix"][0];
    assert!(close(&mau_mix(m[0].as_str().unwrap(), m[1].as_str().unwrap(), m[2].as_f64().unwrap()), m[3].as_str().unwrap()));
}

#[test]
fn theme_mau_generate_matches_golden_208_cases() {
    let g = golden("mau");
    let cases = g["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 208);
    for c in cases {
        let (seed, sc) = (c["seed"].as_u64().unwrap() as u32, scheme(&c["scheme"]));
        let r = mau_generate(sc, seed);
        let label = format!("seed {seed} {sc:?}");
        assert_eq!(r.fallback, c["fallback"].as_bool().unwrap(), "{label}");
        assert_eq!(r.hue, c["hue"].as_f64().unwrap(), "{label} hue");
        assert_maps_close(&label, &r.tokens, &map(&c["tokens"]));
        assert!(mau_passes(&r.tokens), "{label} mau_checks");
        if !c["vars"].is_null() {
            assert_maps_close(&format!("{label} vars"), &mau_vars(&r.tokens, sc), &map(&c["vars"]));
        }
    }
}

#[test]
fn theme_random_100_seeds_pass_mau_and_contrast_report() {
    let g = golden("mau");
    let mut seeds: Vec<u32> = g["cases"].as_array().unwrap().iter().map(|c| c["seed"].as_u64().unwrap() as u32).collect();
    seeds.sort();
    seeds.dedup();
    assert!(seeds.len() >= 100);
    let mut bad = Vec::new();
    for seed in seeds {
        let st = RandomPaletteState { seed, held: false, pins: vec![], upcoming: None };
        for sc in [Scheme::Light, Scheme::Dark] {
            let t = random_tokens(db(), &st, sc).unwrap();
            for c in contrast_report(&t).into_iter().filter(|c| !c.passes()) {
                bad.push(format!("seed {seed} {sc:?} {} on {} {:.2} < {}", c.fg, c.bg, c.ratio, c.min));
            }
        }
    }
    assert!(bad.is_empty(), "{} failures, first: {:?}", bad.len(), &bad[..bad.len().min(8)]);
}
