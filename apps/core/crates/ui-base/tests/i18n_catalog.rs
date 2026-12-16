use ui_base::i18n::{Catalog, Locale};

fn catalog() -> Catalog {
    Catalog::load()
}

#[test]
fn i18n_key_parity_8452() {
    let c = catalog();
    let mut en: Vec<&str> = c.keys(Locale::En).collect();
    let mut vi: Vec<&str> = c.keys(Locale::Vi).collect();
    en.sort_unstable();
    vi.sort_unstable();
    assert!(en.len() >= 8452);
    assert_eq!(en, vi);
}

#[test]
fn i18n_keys_match_web_snapshot() {
    let path = format!("{}/../../../web/src/i18n/__snapshots__/keys.en.txt", env!("CARGO_MANIFEST_DIR"));
    let snap = std::fs::read_to_string(path).unwrap();
    let mut want: Vec<&str> = snap.lines().collect();
    want.sort_unstable();
    let c = catalog();
    let mut got: Vec<&str> = c.keys(Locale::En).filter(|k| !k.starts_with("host.")).collect();
    got.sort_unstable();
    assert_eq!(got, want);
}

#[test]
fn i18n_placeholders_match_between_locales() {
    let c = catalog();
    let mut bad = Vec::new();
    for key in c.keys(Locale::En) {
        let en = c.get(Locale::En, key).unwrap().arg_names();
        let vi = c.get(Locale::Vi, key).unwrap().arg_names();
        if en != vi {
            bad.push(format!("{key}: en={en:?} vi={vi:?}"));
        }
    }
    bad.sort();
    assert!(bad.is_empty(), "{} mismatches:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn i18n_no_middle_dot_or_em_dash() {
    let en = include_str!("../i18n/en.json");
    let vi = include_str!("../i18n/vi.json");
    for (name, text) in [("en", en), ("vi", vi)] {
        assert!(!text.contains('\u{b7}'), "{name} has U+00B7");
        assert!(!text.contains('\u{2014}'), "{name} has U+2014");
    }
}

#[test]
fn i18n_fallback_to_en_then_key() {
    let c = Catalog::from_json(&[r#"{"a":"A en","b":"B en"}"#], &[r#"{"a":"A vi"}"#]).unwrap();
    let args = ui_base::i18n::Args::new();
    assert_eq!(c.t(Locale::Vi, "a", &args), "A vi");
    assert_eq!(c.t(Locale::Vi, "b", &args), "B en");
    assert_eq!(c.t(Locale::Vi, "zzz", &args), "zzz");
    assert!(c.try_t(Locale::Vi, "zzz", &args).is_err());
}

#[test]
fn i18n_extra_overrides_main() {
    let c = Catalog::from_json(&[r#"{"a":"one"}"#, r#"{"a":"two","host.x":"h"}"#], &["{}"]).unwrap();
    let args = ui_base::i18n::Args::new();
    assert_eq!(c.t(Locale::En, "a", &args), "two");
    assert_eq!(c.t(Locale::En, "host.x", &args), "h");
}
