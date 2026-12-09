mod support;
use ui_base::theme::contrast::contrast_report;
use ui_base::theme::resolve::*;
use ui_base::theme::Scheme;

#[test]
fn theme_resolve_loads_22_ids_4_aliases() {
    let d = db();
    assert_eq!(d.schema, 1);
    assert_eq!(d.ids().count(), 22);
    assert_eq!(d.alias_ids().count(), 4);
    assert_eq!(d.canonical("nebula"), "mist");
    assert_eq!(d.canonical("console-next"), "graphite");
    assert!(d.get("dracula").is_some());
}

#[test]
fn theme_resolve_fixed_sets_have_all_keys() {
    let d = db();
    let mut sets = 0;
    for id in d.ids().collect::<Vec<_>>() {
        let def = d.get(id).unwrap();
        if def.is_generated() {
            continue;
        }
        for sc in &def.schemes {
            let t = d.tokens(id, *sc).unwrap();
            assert_eq!(t.len(), 132, "{id} {sc:?}");
            sets += 1;
        }
    }
    assert_eq!(sets, 24);
}

#[test]
fn theme_resolve_scheme_falls_back_to_available() {
    let d = db();
    assert_eq!(d.tokens("galaxy", Scheme::Light), d.tokens("galaxy", Scheme::Dark));
    assert!(d.tokens("nope", Scheme::Dark).is_none());
}

#[test]
fn theme_resolve_custom_and_random_have_full_keys() {
    let d = db();
    let n = d.tokens("mist", Scheme::Dark).unwrap().len();
    for id in ["custom", "random"] {
        for sc in [Scheme::Light, Scheme::Dark] {
            let t = resolve(d, id, sc, &ThemeInputs::default()).unwrap();
            assert_eq!(t.len(), n, "{id} {sc:?}");
        }
    }
    let t = resolve_default("custom", Scheme::Light, &ThemeInputs::default()).unwrap();
    assert_eq!(t["accent"], "#2a7f9e");
    assert_eq!(t["surface"], t["material"]);
    assert!(t["bg-image"].starts_with("radial-gradient"));
}

fn failing_rows() -> (usize, Vec<String>) {
    let d = db();
    let mut bad = Vec::new();
    let mut sets = 0;
    for id in d.ids().collect::<Vec<_>>() {
        let def = d.get(id).unwrap();
        if def.is_generated() {
            continue;
        }
        for sc in &def.schemes {
            sets += 1;
            for c in contrast_report(d.tokens(id, *sc).unwrap()).into_iter().filter(|c| !c.passes()) {
                bad.push(format!("{id}/{} {} on {}", sc.as_str(), c.fg, c.bg));
            }
        }
    }
    bad.sort();
    (sets, bad)
}

#[test]
fn theme_contrast_report_24_sets_match_known_failures() {
    let (sets, bad) = failing_rows();
    assert_eq!(sets, 24);
    let path = format!("{}/tests/golden/contrast_known.json", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("CONTRAST_WRITE").is_ok() {
        std::fs::write(&path, serde_json::to_string_pretty(&bad).unwrap()).unwrap();
    }
    let known: Vec<String> = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(bad, known);
}

#[test]
fn theme_contrast_report_next_palettes_pass() {
    let (_, bad) = failing_rows();
    for id in ["mist", "graphite", "orrery", "galaxy"] {
        let own: Vec<_> = bad.iter().filter(|b| b.starts_with(&format!("{id}/"))).collect();
        assert!(own.is_empty(), "{id}: {own:?}");
    }
}
