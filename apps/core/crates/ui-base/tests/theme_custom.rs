mod support;
use serde_json::Value;
use support::*;
use ui_base::theme::color::*;
use ui_base::theme::custom::*;
use ui_base::theme::resolve::db;
use ui_base::theme::Scheme;

fn cfg_from(v: &Value) -> CustomThemeConfig {
    let o = v.as_object().unwrap();
    let opt = |k: &str| o[k].as_str().map(String::from);
    CustomThemeConfig {
        seed: o["seed"].as_str().unwrap().into(),
        accent: o["accent"].as_str().unwrap().into(),
        glow_a: opt("glowA"),
        glow_b: opt("glowB"),
        tint: opt("tint"),
        auto_glow: o["autoGlow"].as_bool().unwrap(),
        clarity: o["clarity"].as_f64().unwrap(),
        recent: o["recent"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().into()).collect(),
    }
}

fn is_palette(id: &str) -> bool {
    db().is_palette(id)
}

#[test]
fn theme_custom_build_matches_golden() {
    let g = golden("custom");
    for (i, c) in g["cases"].as_array().unwrap().iter().enumerate() {
        let cfg = cfg_from(&c["cfg"]);
        let th = build_custom_theme(&cfg);
        for sc in [Scheme::Light, Scheme::Dark] {
            let want = &c[sc.as_str()];
            let got = th.scheme(sc);
            assert_maps_close(&format!("case {i} {sc:?}"), &got.vars, &map(&want["vars"]));
            assert_eq!(got.adjusted, want["adjusted"].as_bool().unwrap(), "case {i} {sc:?} adjusted");
        }
        let ser: Value = serde_json::from_str(&serialize_custom_theme(&cfg)).unwrap();
        let want: Value = serde_json::from_str(c["serialized"].as_str().unwrap()).unwrap();
        for k in ["v", "seed", "accent", "glowA", "glowB", "tint", "autoGlow", "clarity", "recent"] {
            assert_eq!(ser[k], want[k], "case {i} {k}");
        }
    }
}

#[test]
fn theme_custom_color_primitives_match_golden() {
    let p = &golden("custom")["prims"];
    for row in p["oklch"].as_array().unwrap() {
        let o = hex_to_oklch(row[0].as_str().unwrap());
        for (k, v) in [("l", o.l), ("c", o.c), ("h", o.h)] {
            assert!((v - row[1][k].as_f64().unwrap()).abs() < 1e-9, "{row} {k}");
        }
    }
    for row in p["hsv"].as_array().unwrap() {
        let h = hex_to_hsv(row[0].as_str().unwrap());
        assert!((h.h - row[1]["h"].as_f64().unwrap()).abs() < 1e-9);
        assert!((h.s - row[1]["s"].as_f64().unwrap()).abs() < 1e-9);
        assert_eq!(hsv_to_hex(h), row[2].as_str().unwrap());
    }
    for row in p["contrast"].as_array().unwrap() {
        let r = contrast(hex_to_rgb(row[0].as_str().unwrap()), hex_to_rgb(row[1].as_str().unwrap()));
        assert!((r - row[2].as_f64().unwrap()).abs() < 1e-9);
    }
    for row in p["glass"].as_array().unwrap() {
        let sc = Scheme::parse(row[1].as_str().unwrap()).unwrap();
        assert_eq!(glass_alpha(row[0].as_f64().unwrap(), sc), row[2].as_f64().unwrap());
    }
    for row in p["autoGlow"].as_array().unwrap() {
        let (a, b) = auto_glow_colors(row[0].as_str().unwrap());
        assert!(close(&a, row[1]["a"].as_str().unwrap()) && close(&b, row[1]["b"].as_str().unwrap()), "{row}");
    }
    for row in p["tint"].as_array().unwrap() {
        assert!(close(&effective_tint(&cfg_from(&row[0])), row[1].as_str().unwrap()));
    }
    for row in p["parse"].as_array().unwrap() {
        assert_eq!(parse_hex(row[0].as_str().unwrap()).as_deref(), row[1].as_str());
    }
}

#[test]
fn theme_custom_recent_and_parse_match_golden() {
    let p = &golden("custom")["prims"];
    for row in p["recent"].as_array().unwrap() {
        let list: Vec<String> = row[0].as_array().unwrap().iter().map(|x| x.as_str().unwrap().into()).collect();
        let want: Vec<String> = row[2].as_array().unwrap().iter().map(|x| x.as_str().unwrap().into()).collect();
        assert_eq!(push_recent(&list, row[1].as_str().unwrap()), want);
    }
    for row in p["parseCustom"].as_array().unwrap() {
        let got = parse_custom_theme(row[0].as_str(), &is_palette);
        if row[1].is_null() {
            assert!(got.is_none(), "{row}");
        } else {
            assert_eq!(got.unwrap(), cfg_from(&row[1]), "{row}");
        }
    }
}

#[test]
fn theme_custom_seed_uses_palette_accent() {
    let cfg = db().seed_custom("mist", &[]);
    assert_eq!(cfg.accent, "#2a7f9e");
    assert_eq!(cfg.seed, "mist");
    assert_eq!(db().seed_custom("custom", &[]).seed, "mist");
    assert!(cfg.auto_glow && cfg.clarity == 50.0);
}
