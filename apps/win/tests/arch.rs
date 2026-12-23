use std::fs;
use std::path::{Path, PathBuf};

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("dir").flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn src(sub: &str) -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    rs_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join(sub), &mut files);
    files.into_iter().map(|p| (p.clone(), fs::read_to_string(&p).expect("read"))).collect()
}

#[test]
fn no_comments_and_small_files() {
    for (p, text) in src("src").into_iter().chain(src("tests")) {
        assert!(text.lines().count() <= 400, "{} over 400 lines", p.display());
        for (i, line) in text.lines().enumerate() {
            let t = line.trim_start();
            assert!(!t.starts_with("//") && !t.starts_with("/*"), "comment at {}:{}", p.display(), i + 1);
        }
    }
}

#[test]
fn features_use_kit_and_tokens_only() {
    let banned = [" px(", "(px(", "rgb(", "rgba(", "hsla(", "Rgba8", "font(", "fonts::", "theme.ink", ".child(\"", "gpui::px"];
    for (p, text) in src("src/features") {
        for (i, line) in text.lines().enumerate() {
            for b in banned {
                assert!(!line.contains(b), "{} in {}:{}", b, p.display(), i + 1);
            }
        }
    }
}

#[test]
fn features_do_not_import_each_other() {
    for (p, text) in src("src/features") {
        let own = p
            .strip_prefix(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/features"))
            .ok()
            .and_then(|r| r.components().next())
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .unwrap_or_default();
        for line in text.lines().filter(|l| l.contains("crate::features::")) {
            assert!(line.contains(&format!("crate::features::{own}")), "{} imports another feature: {}", p.display(), line.trim());
        }
    }
}

#[test]
fn os_free_layers_stay_pure() {
    for (p, text) in src("src/vm").into_iter().chain(src("src/ui/kit")) {
        assert!(!text.contains("crate::features::") && !text.contains("crate::app::"), "{} reaches up a layer", p.display());
    }
}

#[test]
fn every_ui_key_in_source_exists_in_both_locales() {
    let prefixes = [
        "rail.",
        "status.",
        "conn.",
        "pane.",
        "term.",
        "ws.",
        "chat.",
        "palette.",
        "cmd.",
        "sbar.",
        "window.",
        "inbox.",
        "launch.",
        "reach.",
        "role.",
        "find.",
        "locale.",
        "tab.",
        "changes.",
        "files.",
        "settings.",
        "notify.",
        "code.",
        "keys.",
        "os.",
        "orbit.",
        "usage.",
        "away.",
        "port.",
        "layout.",
        "chan.",
        "secretGuard.",
        "palette.",
        "prompts.",
        "queue.",
        "plan.",
        "secret.",
        "run.",
        "devices.",
        "set.",
        "tele.",
        "remote.",
        "disk.",
        "history.",
        "x2.",
        "x4.",
        "x5.",
        "res.",
        "devtools.",
        "quota.",
        "release.",
        "w6.",
        "w8.",
        "w9.",
        "k1.",
        "agent.attach.",
        "agent.compact.",
        "agent.ctx.",
        "agent.day.",
        "agent.notes.",
        "agent.overlap.",
        "agent.perm.",
        "agent.resume.",
        "agent.tools.",
        "agent.turn.",
    ];
    let read = |f: &str| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(f)).expect("i18n");
    let all = |l: &str| ["", "p4/", "p5/", "p8/", "p9/", "p10/", "p11/", "r10/", "g5/", "w2/", "w5/", "w6/", "w7/", "w9/", "w8/", "w11/", "w10/", "s5/", "w1p/", "dr/", "x1/", "x2/", "x3/", "x4/", "x5/", "x6/", "k1/"].iter().map(|d| read(&format!("i18n/{d}{l}.json"))).collect::<Vec<_>>().join("\n");
    let (en, vi) = (all("en"), all("vi"));
    for (p, text) in src("src").into_iter().filter(|(p, _)| !p.ends_with("vm/dto.rs") && !p.ends_with("vm/secret_guard.rs") && !p.ends_with("vm/commands.rs")) {
        for token in text.split('"').skip(1).step_by(2) {
            let key_like = prefixes.iter().any(|x| token.starts_with(x)) && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') && token != "cmd.exe";
            if key_like {
                let quoted = format!("\"{token}\":");
                assert!(en.contains(&quoted) && vi.contains(&quoted), "missing i18n key {token} used in {}", p.display());
            }
        }
    }
}

#[test]
fn every_test_file_is_listed_in_a_binary() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |p: &str| fs::read_to_string(root.join(p)).expect(p);
    let suites = read("tests/suite/main.rs");
    let manifest = read("Cargo.toml");
    for entry in fs::read_dir(root.join("tests")).expect("tests").flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".rs") {
            let listed = suites.contains(&format!("\"../{name}\"")) || manifest.contains(&format!("\"tests/{name}\""));
            assert!(listed, "tests/{name} never runs: add it to tests/suite/main.rs");
        }
    }
}
