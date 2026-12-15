mod support;

use std::collections::BTreeSet;
use std::fs;

use serde_json::Value;
use term_core::record::{validate, Step};
use term_core::{ModelConfig, Platform, TermModel};

const REQUIRED: [&str; 30] = [
    "ls-color",
    "color-256",
    "truecolor",
    "sgr-styles",
    "wide-cjk",
    "emoji-zwj",
    "vi-nfc",
    "vi-nfd",
    "vim-alt-screen",
    "htop",
    "claude-idle",
    "claude-running",
    "claude-menu-permission",
    "claude-ask-multi",
    "codex-approval",
    "tui-fullscreen-mouse",
    "powershell-psreadline",
    "zsh-osc633",
    "cmd-error-exit2",
    "cd-osc7",
    "link-win-path",
    "link-rel-path",
    "link-url-hardwrap-ink-box",
    "link-osc8-indent",
    "resize-shrink-120-60",
    "resize-grow-rows",
    "resize-alt-screen",
    "stream-replay-esc-c",
    "stream-chunk-64k-utf8-osc",
    "scrollback-cut",
];

const EXPECT_FILES: [&str; 4] = ["screen.txt", "grid.json", "snapshot.txt", "anchors.json"];

fn names_in(dir: &std::path::Path, ext: &str) -> BTreeSet<String> {
    fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| {
            let p = e.unwrap().path();
            (p.extension()? == ext).then(|| p.file_stem().unwrap().to_string_lossy().into_owned())
        })
        .collect()
}

#[test]
fn every_fixture_loads_validates_and_replays() {
    let root = support::fixtures_dir();
    let bins = names_in(&root.join("bytes"), "bin");
    let jsons = names_in(&root.join("bytes"), "json");
    assert_eq!(bins, jsons, "bin và json phải đi thành cặp");
    let update = std::env::var("UPDATE_EXPECT").is_ok();
    let synthetic: BTreeSet<String> = support::all().iter().map(|c| c.name.to_string()).collect();
    let want: BTreeSet<String> = REQUIRED.iter().map(|s| s.to_string()).collect();
    let missing: Vec<_> = want.difference(&bins).collect();
    assert!(missing.is_empty(), "thiếu case mục 5.1: {missing:?}");
    assert!(bins.len() >= 30);

    for name in &bins {
        let bytes = fs::read(root.join("bytes").join(format!("{name}.bin"))).unwrap();
        let meta: Value = serde_json::from_str(&fs::read_to_string(root.join("bytes").join(format!("{name}.json"))).unwrap()).unwrap();
        validate(&meta, bytes.len()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let files: &[&str] = if synthetic.contains(name) { &EXPECT_FILES } else { &EXPECT_FILES[..1] };
        let screen_path = root.join("expect").join(name).join("screen.txt");

        let mut m = TermModel::new(ModelConfig {
            cols: meta["cols"].as_u64().unwrap() as u16,
            rows: meta["rows"].as_u64().unwrap() as u16,
            scrollback: meta["scrollback"].as_u64().unwrap() as usize,
            platform: Platform::Windows,
        });
        let mut pos = 0;
        for s in meta["steps"].as_array().unwrap() {
            let step = match s["op"].as_str().unwrap() {
                "feed" => Step::Feed { to: s["to"].as_u64().unwrap() as usize, at_ms: 0 },
                _ => Step::Resize { cols: s["cols"].as_u64().unwrap() as u16, rows: s["rows"].as_u64().unwrap() as u16, at_ms: 0 },
            };
            match step {
                Step::Feed { to, .. } => {
                    m.feed(&bytes[pos..to]);
                    pos = to;
                }
                Step::Resize { cols, rows, .. } => m.resize(cols, rows),
            }
        }
        let actual = m.screen_text() + "\n";
        if update && !synthetic.contains(name) {
            fs::create_dir_all(screen_path.parent().unwrap()).unwrap();
            fs::write(&screen_path, &actual).unwrap();
        }
        for f in files {
            let p = root.join("expect").join(name).join(f);
            assert!(p.is_file() && fs::metadata(&p).unwrap().len() > 0, "{name}: thiếu {f}");
        }
        assert_eq!(actual, fs::read_to_string(&screen_path).unwrap(), "{name}");
    }
}

#[test]
fn text_cases_have_the_visible_content_their_name_promises() {
    let root = support::fixtures_dir().join("expect");
    let screen = |n: &str| fs::read_to_string(root.join(n).join("screen.txt")).unwrap();
    assert!(screen("wide-cjk").chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)));
    assert!(screen("link-win-path").contains("C:\\"));
    assert!(screen("vi-nfc").chars().any(|c| c == '\u{1ea1}' || c == '\u{1ebf}' || c == '\u{00e0}' || c == '\u{1ec7}'));
    assert!(screen("vi-nfd").contains('\u{0323}') || screen("vi-nfd").contains('\u{0302}') || screen("vi-nfd").contains('\u{0300}'));
}
