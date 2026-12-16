use serde_json::Value;
use ui_base::i18n::{Args, Catalog, Locale};

#[test]
fn i18n_rust_matches_vue_i18n_on_golden() {
    let path = format!("{}/tests/golden/i18n-plural.json", env!("CARGO_MANIFEST_DIR"));
    let golden: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(golden.len() > 4000);
    let catalog = Catalog::load();
    let mut bad = Vec::new();
    for g in &golden {
        let locale = Locale::parse(g["l"].as_str().unwrap()).unwrap();
        let key = g["k"].as_str().unwrap();
        let mut args = Args::new();
        for (k, v) in g["a"].as_object().unwrap() {
            args = args.set(k, v.as_str().unwrap());
        }
        if let Some(p) = g["p"].as_i64() {
            args = args.plural(p);
        }
        let want = g["o"].as_str().unwrap();
        let got = catalog.try_t(locale, key, &args).unwrap();
        if got != want {
            bad.push(format!("{} {key} p={}: got {got:?} want {want:?}", g["l"], g["p"]));
        }
    }
    assert!(bad.is_empty(), "{} diffs:\n{}", bad.len(), bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn i18n_every_plural_key_is_in_golden_for_0_1_2_5() {
    let path = format!("{}/tests/golden/i18n-plural.json", env!("CARGO_MANIFEST_DIR"));
    let golden: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let catalog = Catalog::load();
    for locale in [Locale::En, Locale::Vi] {
        for key in catalog.keys(locale) {
            if key.starts_with("host.") || !catalog.get(locale, key).unwrap().is_plural() {
                continue;
            }
            for p in [0, 1, 2, 5] {
                let hit = golden.iter().any(|g| g["l"] == locale.as_str() && g["k"] == key && g["p"] == p);
                assert!(hit, "{} {key} plural {p} missing in golden", locale.as_str());
            }
        }
    }
}

#[test]
fn i18n_plain_keys_render_source_unless_golden_overrides() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let golden: Vec<Value> =
        serde_json::from_str(&std::fs::read_to_string(format!("{dir}/tests/golden/i18n-plural.json")).unwrap()).unwrap();
    let catalog = Catalog::load();
    let none = Args::new();
    let mut bad = Vec::new();
    let mut checked = 0;
    for locale in [Locale::En, Locale::Vi] {
        let raw: serde_json::Map<String, Value> =
            serde_json::from_str(&std::fs::read_to_string(format!("{dir}/i18n/{}.json", locale.as_str())).unwrap()).unwrap();
        for (key, v) in &raw {
            let src = v.as_str().unwrap();
            if src.contains(['{', '|']) || golden.iter().any(|g| g["l"] == locale.as_str() && g["k"] == key.as_str()) {
                continue;
            }
            checked += 1;
            if catalog.try_t(locale, key, &none).unwrap() != src {
                bad.push(format!("{} {key}", locale.as_str()));
            }
        }
    }
    assert!(checked > 10000);
    assert!(bad.is_empty(), "{bad:?}");
}
