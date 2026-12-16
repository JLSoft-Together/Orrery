use serde::Deserialize;
use std::sync::OnceLock;

const MANIFEST: &str = include_str!("../../../../../assets/fonts/manifest.json");

pub const SYSTEM_ID: &str = "system";
pub const CODE_SIZE_MIN: u8 = 10;
pub const CODE_SIZE_MAX: u8 = 24;
pub const CODE_SIZE_DEFAULT: u8 = 13;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Code,
    Ui,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Bundled,
    System,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct FontFile {
    pub file: String,
    pub weight: [u16; 2],
    pub postscript: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub family: String,
    pub source: Source,
    pub platforms: &'static [&'static str],
    pub variable: bool,
    pub vietnamese: bool,
    pub files: Vec<FontFile>,
}

#[derive(Deserialize)]
struct Manifest {
    fonts: Vec<ManifestFont>,
}

#[derive(Deserialize)]
struct ManifestFont {
    id: String,
    name: String,
    kind: Kind,
    family: String,
    variable: bool,
    vietnamese: bool,
    files: Vec<FontFile>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    pub id: String,
    pub family: Option<String>,
    pub fallbacks: Vec<String>,
    pub bundled: bool,
}

fn system(id: &str, name: &str, kind: Kind, family: &str, platforms: &'static [&'static str]) -> Entry {
    Entry {
        id: id.into(),
        name: name.into(),
        kind,
        family: family.into(),
        source: Source::System,
        platforms,
        variable: false,
        vietnamese: true,
        files: Vec::new(),
    }
}

fn build() -> Vec<Entry> {
    let man: Manifest = serde_json::from_str(MANIFEST).expect("assets/fonts/manifest.json");
    let bundled = |kind: Kind| -> Vec<Entry> {
        man.fonts
            .iter()
            .filter(|f| f.kind == kind)
            .map(|f| Entry {
                id: f.id.clone(),
                name: f.name.clone(),
                kind,
                family: f.family.clone(),
                source: Source::Bundled,
                platforms: &[],
                variable: f.variable,
                vietnamese: f.vietnamese,
                files: f.files.clone(),
            })
            .collect()
    };
    let mut all = vec![system(SYSTEM_ID, "System", Kind::Code, "", &[]), system("consolas", "Consolas", Kind::Code, "Consolas", &["win32"])];
    all.extend(bundled(Kind::Code));
    all.push(system("menlo", "Menlo", Kind::Code, "Menlo", &["darwin"]));
    all.push(system("courier-new", "Courier New", Kind::Code, "Courier New", &[]));
    all.push(system(SYSTEM_ID, "System", Kind::Ui, "", &[]));
    all.extend(bundled(Kind::Ui));
    all
}

fn all() -> &'static [Entry] {
    static CELL: OnceLock<Vec<Entry>> = OnceLock::new();
    CELL.get_or_init(build)
}

pub fn list(kind: Kind) -> Vec<&'static Entry> {
    all().iter().filter(|e| e.kind == kind).collect()
}

pub fn bundled() -> Vec<&'static Entry> {
    all().iter().filter(|e| e.source == Source::Bundled).collect()
}

pub fn is_id(kind: Kind, id: &str) -> bool {
    all().iter().any(|e| e.kind == kind && e.id == id)
}

pub fn entry(kind: Kind, id: &str) -> &'static Entry {
    all().iter().find(|e| e.kind == kind && e.id == id).unwrap_or_else(|| all().iter().find(|e| e.kind == kind).expect("system entry"))
}

pub fn visible(kind: Kind, platform: &str) -> Vec<&'static Entry> {
    list(kind).into_iter().filter(|e| e.platforms.is_empty() || e.platforms.contains(&platform)).collect()
}

pub fn clamp_code_size(n: f64) -> u8 {
    if n.is_finite() { n.round().clamp(f64::from(CODE_SIZE_MIN), f64::from(CODE_SIZE_MAX)) as u8 } else { CODE_SIZE_DEFAULT }
}

pub fn fallbacks(kind: Kind, platform: &str) -> Vec<String> {
    let names: &[&str] = match (kind, platform) {
        (Kind::Code, "win32") => &["Cascadia Mono", "Consolas"],
        (Kind::Code, "darwin") => &["SF Mono", "Menlo"],
        (Kind::Code, _) => &["monospace"],
        (Kind::Ui, "win32") => &["Segoe UI Variable Text", "Segoe UI"],
        (Kind::Ui, "darwin") => &[".SystemUIFont"],
        (Kind::Ui, _) => &["sans-serif"],
    };
    names.iter().map(|s| (*s).to_owned()).collect()
}

pub fn resolve(kind: Kind, id: &str, platform: &str, installed: &dyn Fn(&str) -> bool) -> Resolved {
    let e = entry(kind, id);
    let usable = match e.source {
        Source::Bundled => true,
        Source::System => !e.family.is_empty() && installed(&e.family),
    };
    let mut chain = fallbacks(kind, platform);
    if usable {
        chain.retain(|f| *f != e.family);
        Resolved { id: e.id.clone(), family: Some(e.family.clone()), fallbacks: chain, bundled: e.source == Source::Bundled }
    } else {
        let mut it = chain.into_iter();
        let family = it.next();
        Resolved { id: SYSTEM_ID.into(), family, fallbacks: it.collect(), bundled: false }
    }
}

pub fn weight_for(e: &Entry, wanted: u16) -> u16 {
    if e.variable {
        let [lo, hi] = e.files.first().map_or([400, 400], |f| f.weight);
        return wanted.clamp(lo, hi);
    }
    e.files.iter().map(|f| f.weight[0]).min_by_key(|w| w.abs_diff(wanted)).unwrap_or(wanted)
}

pub fn file_for(e: &Entry, wanted: u16) -> Option<&FontFile> {
    if e.variable {
        return e.files.first();
    }
    e.files.iter().min_by_key(|f| f.weight[0].abs_diff(wanted))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn web_ids(section: &str) -> Vec<String> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../web/src/core/lib/fonts.ts");
        let src = std::fs::read_to_string(path).expect("fonts.ts");
        let start = src.find(section).expect(section);
        let body = &src[start..];
        let end = body.find("\n]").expect("end");
        body[..end].lines().filter_map(|l| l.split("id: '").nth(1)).map(|r| r.split('\'').next().unwrap().to_owned()).collect()
    }

    fn ids(kind: Kind) -> Vec<String> {
        list(kind).iter().map(|e| e.id.clone()).collect()
    }

    #[test]
    fn fonts_catalog_matches_web_order() {
        assert_eq!(ids(Kind::Code), web_ids("export const CODE_FONTS"));
        assert_eq!(ids(Kind::Ui), web_ids("export const UI_FONTS"));
    }

    #[test]
    fn fonts_nineteen_bundled_families() {
        let b = bundled();
        assert_eq!(b.len(), 19);
        assert_eq!(b.iter().filter(|e| e.kind == Kind::Code).count(), 10);
        assert_eq!(b.iter().filter(|e| e.kind == Kind::Ui).count(), 9);
        assert!(b.iter().all(|e| !e.files.is_empty()));
    }

    #[test]
    fn fonts_ui_bundled_cover_vietnamese() {
        assert!(bundled().iter().filter(|e| e.kind == Kind::Ui).all(|e| e.vietnamese));
        let gaps: Vec<&str> = bundled().iter().filter(|e| !e.vietnamese).map(|e| e.id.as_str()).collect();
        assert_eq!(gaps, ["fira-code", "ubuntu-mono"]);
    }

    #[test]
    fn fonts_visible_by_platform() {
        let win: Vec<_> = visible(Kind::Code, "win32").iter().map(|e| e.id.clone()).collect();
        let mac: Vec<_> = visible(Kind::Code, "darwin").iter().map(|e| e.id.clone()).collect();
        assert!(win.contains(&"consolas".to_owned()) && !win.contains(&"menlo".to_owned()));
        assert!(mac.contains(&"menlo".to_owned()) && !mac.contains(&"consolas".to_owned()));
    }

    #[test]
    fn fonts_resolve_bundled_and_system() {
        let r = resolve(Kind::Ui, "inter", "win32", &|_| false);
        assert_eq!((r.family.as_deref(), r.bundled), (Some("Inter"), true));
        assert_eq!(r.fallbacks, ["Segoe UI Variable Text", "Segoe UI"]);
        let gone = resolve(Kind::Code, "consolas", "win32", &|_| false);
        assert_eq!((gone.id.as_str(), gone.family.as_deref()), ("system", Some("Cascadia Mono")));
        let there = resolve(Kind::Code, "consolas", "win32", &|f| f == "Consolas");
        assert_eq!(there.family.as_deref(), Some("Consolas"));
        assert_eq!(resolve(Kind::Ui, "nope", "darwin", &|_| true).id, "system");
    }

    #[test]
    fn fonts_weight_variable_clamps_static_snaps() {
        assert_eq!(weight_for(entry(Kind::Code, "jetbrains-mono"), 900), 800);
        assert_eq!(weight_for(entry(Kind::Code, "jetbrains-mono"), 50), 100);
        let plex = entry(Kind::Code, "ibm-plex-mono");
        assert_eq!(weight_for(plex, 700), 600);
        assert_eq!(file_for(plex, 500).map(|f| f.file.as_str()), Some("ibm-plex-mono-medium.ttf"));
        assert_eq!(file_for(entry(Kind::Ui, "inter"), 700).map(|f| f.file.as_str()), Some("inter.ttf"));
    }

    #[test]
    fn fonts_code_size_clamp() {
        assert_eq!(clamp_code_size(f64::NAN), 13);
        assert_eq!(clamp_code_size(3.0), 10);
        assert_eq!(clamp_code_size(99.0), 24);
        assert_eq!(clamp_code_size(14.4), 14);
    }

    #[test]
    fn fonts_files_exist_on_disk() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets/fonts");
        for e in bundled() {
            for f in &e.files {
                assert!(std::path::Path::new(dir).join(&f.file).exists(), "{}", f.file);
            }
        }
    }
}
