use super::plan::{noads_define, noads_flavor, KeyFact};
use crate::release_check::scan::{read_text, walk_sources, AppTarget};
use crate::run::android::env::read_property;
use crate::util::mtime_ms;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;

const OUT_DEPTH: usize = 6;
const OUT_MAX: usize = 300;

fn join(a: &str, b: &str) -> String {
    Path::new(a).join(b).to_string_lossy().to_string()
}

fn gradle_text(app: &AppTarget) -> Option<String> {
    ["build.gradle.kts", "build.gradle"].iter().find_map(|f| read_text(&join(&app.module, f)))
}

pub fn key_fact(app: &AppTarget) -> KeyFact {
    let gradle = gradle_text(app).unwrap_or_default();
    let props = [join(&app.gradle_root, "key.properties"), join(&app.module, "key.properties")];
    let Some((file, text)) = props.iter().find_map(|f| read_text(f).map(|t| (f.clone(), t))) else {
        return if gradle.contains("key.properties") { KeyFact::PropsMissing(props[0].clone()) } else { KeyFact::NotUsed };
    };
    let Some(store) = read_property(&text, "storeFile").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) else { return KeyFact::StoreKeyMissing(file) };
    let candidates = if Path::new(&store).is_absolute() { vec![store.clone()] } else { vec![join(&app.module, &store), join(&app.gradle_root, &store)] };
    match candidates.iter().find(|c| Path::new(c).is_file()) {
        Some(found) => KeyFact::Found(crate::util::basename(found)),
        None => KeyFact::StoreMissing(candidates[0].clone()),
    }
}

pub fn noads_of(app: &AppTarget) -> Option<(String, bool)> {
    if app.kind == "flutter" {
        let lib = join(&app.dir, "lib");
        return walk_sources(&[lib], &app.dir).into_iter().filter(|(f, _)| f.ends_with(".dart")).find_map(|(f, _)| read_text(&f).and_then(|t| noads_define(&t))).map(|d| (d, false));
    }
    gradle_text(app).and_then(|t| noads_flavor(&t)).map(|f| (f, true))
}

pub fn out_dirs(app: &AppTarget) -> Vec<String> {
    if app.kind == "flutter" {
        vec![join(&join(&join(&app.dir, "build"), "app"), "outputs")]
    } else {
        vec![join(&join(&app.module, "build"), "outputs")]
    }
}

pub fn list_outputs(dirs: &[String]) -> Vec<(String, f64)> {
    fn walk(dir: &Path, depth: usize, out: &mut Vec<(String, f64)>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            if out.len() >= OUT_MAX {
                return;
            }
            let Ok(t) = e.file_type() else { continue };
            let p = e.path();
            if t.is_dir() && depth < OUT_DEPTH {
                walk(&p, depth + 1, out);
            } else if t.is_file() {
                let l = p.to_string_lossy().to_ascii_lowercase();
                if l.ends_with(".apk") || l.ends_with(".aab") {
                    if let Ok(m) = e.metadata() {
                        out.push((p.to_string_lossy().to_string(), mtime_ms(&m)));
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    for d in dirs {
        walk(Path::new(d), 0, &mut out);
    }
    out
}

pub fn file_sha256(path: &str) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Some(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp() -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("ccm-relbuild-{}", crate::util::uuid()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn target(dir: &Path, kind: &'static str) -> AppTarget {
        let s = dir.to_string_lossy().to_string();
        if kind == "flutter" {
            AppTarget { kind, dir: s.clone(), name: "demo".into(), module: join(&join(&s, "android"), "app"), gradle_root: join(&s, "android") }
        } else {
            AppTarget { kind, dir: join(&s, "app"), name: ":app".into(), module: join(&s, "app"), gradle_root: s }
        }
    }

    #[test]
    fn keystore_fact_follows_key_properties() {
        let d = tmp();
        let app = target(&d, "flutter");
        std::fs::create_dir_all(&app.module).unwrap();
        assert_eq!(key_fact(&app), KeyFact::NotUsed);
        std::fs::write(join(&app.module, "build.gradle"), "def p = rootProject.file('key.properties')").unwrap();
        assert!(matches!(key_fact(&app), KeyFact::PropsMissing(_)));
        std::fs::write(join(&app.gradle_root, "key.properties"), "storePassword=secret\nkeyAlias=up\n").unwrap();
        assert!(matches!(key_fact(&app), KeyFact::StoreKeyMissing(_)));
        std::fs::write(join(&app.gradle_root, "key.properties"), "storePassword=secret\nstoreFile=../upload.jks\n").unwrap();
        assert!(matches!(key_fact(&app), KeyFact::StoreMissing(_)));
        std::fs::write(join(&app.gradle_root, "upload.jks"), "x").unwrap();
        assert_eq!(key_fact(&app), KeyFact::Found("upload.jks".into()));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn finds_no_ads_define_outputs_and_hash() {
        let d = tmp();
        let app = target(&d, "flutter");
        std::fs::create_dir_all(join(&app.dir, "lib")).unwrap();
        std::fs::write(join(&join(&app.dir, "lib"), "flags.dart"), "const k = bool.fromEnvironment('NO_ADS');").unwrap();
        assert_eq!(noads_of(&app), Some(("NO_ADS".into(), false)));
        let out = join(&out_dirs(&app)[0], "flutter-apk");
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(join(&out, "app-release.apk"), "abc").unwrap();
        std::fs::write(join(&out, "notes.txt"), "x").unwrap();
        let list = list_outputs(&out_dirs(&app));
        assert_eq!(list.len(), 1);
        assert_eq!(file_sha256(&list[0].0).as_deref(), Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
        let _ = std::fs::remove_dir_all(d);
    }
}
