use std::collections::BTreeSet;

use serde_json::Value;
use ui_base::i18n::{Catalog, Locale};

fn owners() -> serde_json::Map<String, Value> {
    let path = format!("{}/i18n/owners.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    serde_json::from_str::<Value>(&text).unwrap().as_object().unwrap().clone()
}

fn namespaces(locale: Locale) -> BTreeSet<String> {
    Catalog::load()
        .keys(locale)
        .filter(|k| !k.starts_with("host."))
        .map(|k| k.split('.').next().unwrap().to_string())
        .collect()
}

#[test]
fn i18n_namespace_count_223() {
    assert_eq!(namespaces(Locale::En).len(), 223);
}

#[test]
fn i18n_every_namespace_has_owner() {
    let owners = owners();
    for locale in [Locale::En, Locale::Vi] {
        let missing: Vec<String> = namespaces(locale)
            .into_iter()
            .filter(|n| !owners.contains_key(n))
            .collect();
        assert!(missing.is_empty(), "namespace without owner: {missing:?}");
    }
}

#[test]
fn i18n_no_owner_for_unknown_namespace() {
    let known = namespaces(Locale::En);
    let owners = owners();
    let stale: Vec<&String> = owners.keys().filter(|n| !known.contains(*n)).collect();
    assert!(stale.is_empty(), "owner for missing namespace: {stale:?}");
}

#[test]
fn i18n_owner_entries_well_formed() {
    for (ns, entry) in owners() {
        let wp = entry["wp"].as_str().unwrap_or("");
        let parity = entry["parity"].as_str().unwrap_or("");
        assert!(wp.starts_with("WP-0"), "{ns}: wp {wp:?}");
        assert!(parity.starts_with("SPEC-0"), "{ns}: parity {parity:?}");
    }
}
