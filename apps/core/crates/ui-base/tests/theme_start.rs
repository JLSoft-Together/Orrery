mod support;
use support::*;
use ui_base::theme::random::*;
use ui_base::theme::start::*;
use ui_base::theme::Scheme;

fn s(v: &serde_json::Value) -> Option<&str> {
    v.as_str()
}

#[test]
fn theme_start_theme_matches_golden() {
    let g = golden("themes");
    let rows = g["start"].as_array().unwrap();
    assert_eq!(rows.len(), 126);
    for r in rows {
        let got = start_theme(s(&r["stored"]), s(&r["migration"]), r["light"].as_bool().unwrap());
        assert_eq!(got.theme, r["out"]["theme"].as_str().unwrap(), "{r}");
        assert_eq!(got.migrate, r["out"]["migrate"].as_bool().unwrap(), "{r}");
    }
}

#[test]
fn theme_toggle_variant_mode_match_golden() {
    let g = golden("themes");
    for r in g["toggle"].as_array().unwrap() {
        assert_eq!(toggle_target(r[0].as_str().unwrap()), r[1].as_str().unwrap());
    }
    for r in g["variants"].as_array().unwrap() {
        let mode = Scheme::parse(r[1].as_str().unwrap()).unwrap();
        assert_eq!(variant_for(r[0].as_str().unwrap(), mode), r[2].as_str().unwrap(), "{r}");
    }
    for r in g["modeOf"].as_array().unwrap() {
        assert_eq!(mode_of(r[0].as_str().unwrap()).as_str(), r[1].as_str().unwrap());
    }
    assert_eq!(g["migration"].as_str().unwrap(), THEME_MIGRATION);
    assert_eq!(default_theme(true), g["defaults"][0].as_str().unwrap());
    assert_eq!(default_theme(false), g["defaults"][1].as_str().unwrap());
}

#[test]
fn theme_start_meta_matches_web_table() {
    let g = golden("themes");
    let meta = g["meta"].as_array().unwrap();
    assert_eq!(meta.len(), THEMES.len());
    for (m, t) in meta.iter().zip(THEMES.iter()) {
        assert_eq!(m["id"].as_str().unwrap(), t.id);
        assert_eq!(m["mode"].as_str().unwrap(), t.mode.as_str());
        assert_eq!(s(&m["pair"]), t.pair);
        assert_eq!(m["legacy"].as_bool().unwrap(), t.legacy);
        assert_eq!(m["isDefault"].as_bool().unwrap(), t.is_default);
        assert_eq!(m["stars"].as_bool().unwrap(), t.stars);
    }
    assert!(has_stars("galaxy") && !has_stars("orrery-dark"));
}

fn state(v: &serde_json::Value) -> RandomPaletteState {
    parse_random_palette(Some(&v.to_string())).unwrap_or_else(|| {
        let o = v.as_object().unwrap();
        RandomPaletteState {
            seed: o["seed"].as_u64().unwrap() as u32,
            held: o["held"].as_bool().unwrap(),
            pins: o["pins"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect(),
            upcoming: o["upcoming"].as_u64().map(|x| x as u32),
        }
    })
}

#[test]
fn theme_random_reducers_match_golden() {
    let g = golden("random");
    let mut n = 100u32;
    let mut nx = || {
        n += 1;
        n - 1
    };
    let fresh = fresh_random_palette(&mut nx);
    assert_eq!(fresh, state(&g["fresh"]));
    assert_eq!(launch_random_palette(None, &mut nx), state(&g["launchNull"]));
    let held = RandomPaletteState { held: true, upcoming: None, ..fresh.clone() };
    assert_eq!(launch_random_palette(Some(&held), &mut nx), state(&g["launchHeld"]));
    assert_eq!(launch_random_palette(Some(&fresh), &mut nx), state(&g["launch"]));
    assert_eq!(reshuffle_random_palette(&fresh, &mut nx), state(&g["reshuffle"]));
    let hold = hold_random_palette(&fresh);
    assert_eq!(hold, state(&g["hold"]));
    assert_eq!(pick_random_pin(&hold, hold.seed), state(&g["pick"]));
    assert_eq!(pick_random_pin(&hold, 99999), state(&g["pickBad"]));
    assert_eq!(drop_random_pin(&hold, hold.seed), state(&g["drop"]));
}

#[test]
fn theme_random_pins_cap_and_parse() {
    let g = golden("random");
    let mut st = RandomPaletteState { seed: 0, held: false, pins: vec![], upcoming: Some(109) };
    for i in 0..9 {
        st = hold_random_palette(&RandomPaletteState { seed: 1000 + i, ..st });
    }
    assert_eq!(st, state(&g["many"]));
    assert_eq!(st.pins.len(), RANDOM_PINS_MAX);
    for row in g["parse"].as_array().unwrap() {
        let got = parse_random_palette(row[0].as_str());
        if row[1].is_null() {
            assert!(got.is_none(), "{row}");
        } else {
            assert_eq!(got.unwrap(), state(&row[1]), "{row}");
        }
    }
}

#[test]
fn theme_random_serialize_has_css_for_both_seeds() {
    let g = golden("random");
    let st = RandomPaletteState { seed: 5, held: false, pins: vec![], upcoming: Some(6) };
    let got: serde_json::Value = serde_json::from_str(&serialize_random_palette(&st)).unwrap();
    let want: serde_json::Value = serde_json::from_str(g["serialized"].as_str().unwrap()).unwrap();
    for sc in ["light", "dark"] {
        for key in ["css", "upcomingCss"] {
            assert_maps_close(&format!("{key} {sc}"), &map(&got[key][sc]), &map(&want[key][sc]));
        }
    }
    assert_eq!(got["pins"], want["pins"]);
}
