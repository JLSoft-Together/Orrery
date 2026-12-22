use super::bundle::{Archive, BundleError};
use super::bundle_select::{classify, file_name, norm_abi, select, Part, Profile, Role};
use super::bundle_toc::{parse_toc, Toc, TocApk, TocError, TocVariant};
use std::collections::HashSet;
use serde_json::Value;

const META_MAX: u64 = 4 * 1024 * 1024;
const OBB_DIR: &str = "Android/obb/";
const DATA_DIR: &str = "Android/data/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expansion {
    pub entry: String,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub declared: Option<String>,
    pub parts: Vec<Part>,
    pub expansions: Vec<Expansion>,
    pub skipped: Vec<String>,
}

fn apk_entries(a: &Archive, skip: &str) -> Vec<Part> {
    a.entries
        .iter()
        .filter(|e| e.name.to_ascii_lowercase().ends_with(".apk") && !(e.name.starts_with(skip) && !skip.is_empty()))
        .map(|e| Part { role: classify(file_name(&e.name)), entry: e.name.clone() })
        .collect()
}

fn ensure_base(parts: &mut [Part], package: Option<&str>) {
    if parts.iter().any(|p| p.role == Role::Base) {
        return;
    }
    let named = |p: &Part| {
        let stem = file_name(&p.entry).trim_end_matches(".apk");
        stem == "universal" || package == Some(stem)
    };
    if let Some(i) = parts.iter().position(named).or_else(|| parts.iter().position(|p| p.role == Role::Feature)) {
        parts[i].role = Role::Base;
    }
}

fn json_of(a: &mut Archive, name: &str) -> Result<Value, BundleError> {
    serde_json::from_slice(&a.read(name, META_MAX)?).map_err(|_| BundleError::Bad)
}

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

fn undeclared(a: &Archive, out: &mut Vec<Expansion>) -> Result<(), BundleError> {
    for e in a.entries.iter().filter(|e| !e.name.ends_with('/')) {
        if e.name.starts_with(DATA_DIR) {
            return Err(BundleError::Unsafe);
        }
        if e.name.starts_with(OBB_DIR) && !out.iter().any(|o| o.entry == e.name) {
            out.push(Expansion { entry: e.name.clone(), target: e.name.clone() });
        }
    }
    Ok(())
}

fn xapk(a: &mut Archive, profile: &Profile) -> Result<Plan, BundleError> {
    let man = json_of(a, "manifest.json")?;
    let declared = text(&man, "package_name").map(str::to_string);
    let list = |key: &str| man.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    let mut parts = Vec::new();
    for split in list("split_apks") {
        let entry = text(&split, "file").ok_or(BundleError::Bad)?;
        a.find(entry).ok_or(BundleError::NoSplit)?;
        let role = match text(&split, "id") {
            Some("base") => Role::Base,
            Some(id) => classify(id),
            None => classify(file_name(entry)),
        };
        if !parts.iter().any(|p: &Part| p.entry == entry) {
            parts.push(Part { entry: entry.to_string(), role });
        }
    }
    if parts.is_empty() {
        parts = apk_entries(a, "Android/");
    }
    ensure_base(&mut parts, declared.as_deref());
    let mut expansions = Vec::new();
    for ex in list("expansions") {
        let entry = text(&ex, "file").or_else(|| text(&ex, "install_path")).ok_or(BundleError::Bad)?;
        a.find(entry).ok_or(BundleError::Bad)?;
        let target = text(&ex, "install_path").unwrap_or(entry);
        expansions.push(Expansion { entry: entry.to_string(), target: target.to_string() });
    }
    undeclared(a, &mut expansions)?;
    unique(expansions.iter().map(|x| x.entry.as_str()), BundleError::Unsafe)?;
    unique(expansions.iter().map(|x| x.target.as_str()), BundleError::Unsafe)?;
    Ok(Plan { declared, parts: select(parts, profile)?, expansions, skipped: Vec::new() })
}

fn apkm(a: &mut Archive, profile: &Profile) -> Result<Plan, BundleError> {
    let info = json_of(a, "info.json")?;
    let declared = text(&info, "pname").map(str::to_string);
    let mut parts = apk_entries(a, "");
    ensure_base(&mut parts, declared.as_deref());
    let mut expansions = Vec::new();
    undeclared(a, &mut expansions)?;
    Ok(Plan { declared, parts: select(parts, profile)?, expansions, skipped: Vec::new() })
}

fn unique<'a>(items: impl Iterator<Item = &'a str>, error: BundleError) -> Result<(), BundleError> {
    let mut seen = HashSet::new();
    for item in items {
        if !seen.insert(item) {
            return Err(error);
        }
    }
    Ok(())
}

fn toc_role(a: &TocApk) -> Role {
    if let Some(abi) = a.abis.first() {
        Role::Abi(abi.clone())
    } else if let Some(d) = a.densities.first() {
        Role::Density(d.clone())
    } else if !a.langs.is_empty() {
        Role::Lang
    } else if a.split_id.as_deref().is_none_or(str::is_empty) {
        Role::Base
    } else {
        Role::Feature
    }
}

fn standalone_for<'a>(list: &[&'a TocVariant], profile: &Profile) -> Result<&'a TocVariant, BundleError> {
    let abis_of = |v: &TocVariant| v.apks.iter().flat_map(|a| a.abis.iter()).cloned().collect::<Vec<_>>();
    for abi in profile.abis.iter().map(|a| norm_abi(a)) {
        if let Some(v) = list.iter().filter(|v| abis_of(v).contains(&abi)).max_by_key(|v| v.min_sdk) {
            return Ok(v);
        }
    }
    let any = list.iter().filter(|v| abis_of(v).is_empty()).max_by_key(|v| v.min_sdk);
    any.copied().ok_or(if list.is_empty() { BundleError::NoSplit } else { BundleError::Abi })
}

fn bundletool(a: &mut Archive, toc: Toc, profile: &Profile) -> Result<Plan, BundleError> {
    let eligible: Vec<&TocVariant> = toc.variants.iter().filter(|v| !v.apks.is_empty() && v.min_sdk <= profile.sdk && !v.apks.iter().any(|x| x.excluded)).collect();
    let split = eligible.iter().filter(|v| v.apks.iter().all(|x| !x.standalone && (x.split_id.is_some() || x.is_master))).max_by_key(|v| v.min_sdk);
    for v in &toc.variants {
        unique(v.apks.iter().map(|x| x.path.as_str()), BundleError::Bad)?;
    }
    let skipped = toc.assets.iter().filter(|s| !s.install_time).map(|s| s.name.clone()).collect();
    let assets: Vec<&TocApk> = toc.assets.iter().filter(|s| s.install_time).flat_map(|s| s.apks.iter()).collect();
    let part = |x: &TocApk| Part { entry: x.path.clone(), role: toc_role(x) };
    let parts = match split {
        Some(v) => select(v.apks.iter().chain(assets.iter().copied()).map(part).collect(), profile)?,
        None => {
            let alone: Vec<&TocVariant> = eligible.iter().filter(|v| v.apks.iter().all(|x| x.standalone)).copied().collect();
            let v = standalone_for(&alone, profile)?;
            let first = v.apks.first().ok_or(BundleError::NoSplit)?;
            vec![Part { entry: first.path.clone(), role: Role::Base }]
        }
    };
    unique(parts.iter().map(|p| p.entry.as_str()), BundleError::Bad)?;
    if parts.iter().any(|p| a.find(&p.entry).is_none()) {
        return Err(BundleError::NoSplit);
    }
    Ok(Plan { declared: toc.package.clone(), parts, expansions: Vec::new(), skipped })
}

pub fn plan(a: &mut Archive, profile: &Profile) -> Result<Plan, BundleError> {
    if a.find("AndroidManifest.xml").is_some() {
        return Err(BundleError::Bad);
    }
    if a.find("toc.pb").is_some() {
        let toc = parse_toc(&a.read("toc.pb", META_MAX)?).map_err(|e| match e {
            TocError::Bad => BundleError::Bad,
            TocError::Assets => BundleError::Assets,
        })?;
        return bundletool(a, toc, profile);
    }
    if a.find("manifest.json").is_some() {
        return xapk(a, profile);
    }
    if a.find("info.json").is_some() {
        return apkm(a, profile);
    }
    let mut parts = apk_entries(a, "standalones/");
    ensure_base(&mut parts, None);
    Ok(Plan { declared: None, parts: select(parts, profile)?, expansions: Vec::new(), skipped: Vec::new() })
}
