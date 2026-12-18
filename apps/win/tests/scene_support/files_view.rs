use super::super::Scene;
use gpui::{AnyView, App, AppContext, Window};
use orrery_win::features::files::{FilesView, ViewMode};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::files::SampleFileSource;
use serde_json::{Value, json};
use std::sync::Arc;

const MARKDOWN: &str = "# Orrery files\n\nA **read-only** viewer with `inline code`, *emphasis* and a [relative link](docs/guide.md) next to an [external one](https://example.com).\n\n## Checklist\n\n- Images fit the frame\n- Markdown renders blocks\n- JSON opens as a tree\n\n> Raw <b>HTML</b> stays plain text.\n\n| Kind | Limit |\n|---|---|\n| Text | 2 MB |\n| Image | 32 MB |\n\n```rust\nfn main() {\n    println!(\"hello\");\n}\n```\n\n---\n\nThe end.\n";

const WIDE: &str = "# Wide table\n\n| id | name | owner | status | region | tier | created | updated | size | tags | notes | link |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n| 1 | alpha | ana | open | eu | gold | 2026-01-01 | 2026-02-01 | 12 | a,b | first | docs |\n| 2 | beta | ben | closed | us | silver | 2026-01-02 | 2026-02-02 | 30 | c | second | docs |\n| 3 | gamma | cy | open | ap | bronze | 2026-01-03 | 2026-02-03 | 7 | d,e | third | docs |\n\n> A quote under a table with a bar and a tint.\n\n```rust\nfn very_long_line() { println!(\"this line is much longer than the preview column so the block scrolls inside itself instead of widening the page\"); }\n```\n";

const JSON: &str = r#"{"name": "orrery", "name": "orrery", "big": 123456789012345678901234567890, "version": "1.4.0", "private": true, "scripts": {"dev": "vite", "build": "vite build", "test": "vitest run"}, "workspaces": ["apps/*", "packages/*"], "config": {"port": 4317, "retries": null, "nested": {"deep": {"leaf": 1.5}}}}"#;

fn view_with(path: &'static str, reply: Value, cx: &mut App) -> gpui::Entity<FilesView> {
    cx.set_global(ChannelHub(Arc::new(FakeChannels::default().with("ccm:read-file", reply))));
    cx.new(|cx| {
        let mut v = FilesView::new("/r".into(), Arc::new(SampleFileSource), cx);
        v.open_file(path, None, cx);
        v
    })
}

fn text(path: &'static str, body: &str, cx: &mut App) -> AnyView {
    view_with(path, json!({"kind": "text", "text": body}), cx).into()
}

fn image(_: &mut Window, cx: &mut App) -> AnyView {
    let file = std::env::temp_dir().join("orrery-scene-image.png");
    image::RgbaImage::from_fn(480, 300, |x, y| image::Rgba([(x * 255 / 480) as u8, (y * 255 / 300) as u8, 180, 255])).save(&file).expect("png");
    view_with("/r/preview.png", json!({"kind": "image", "path": file.to_string_lossy(), "size": 90_000}), cx).into()
}

fn markdown(_: &mut Window, cx: &mut App) -> AnyView {
    text("/r/README.md", MARKDOWN, cx)
}

fn markdown_wide(_: &mut Window, cx: &mut App) -> AnyView {
    text("/r/WIDE.md", WIDE, cx)
}

fn json_tree(_: &mut Window, cx: &mut App) -> AnyView {
    text("/r/package.json", JSON, cx)
}

fn to_tree(view: &AnyView, _: &mut Window, cx: &mut App) {
    if let Ok(v) = view.clone().downcast::<FilesView>() {
        v.update(cx, |v, cx| {
            v.set_doc_mode(ViewMode::Preview, cx);
            v.tree_toggle("scripts", cx);
            v.tree_toggle("config", cx);
        });
    }
}

fn code(_: &mut Window, cx: &mut App) -> AnyView {
    text("/r/src/main.rs", "fn main() {\n    let name = \"Vie\u{0302}\u{0323}t\";\n    println!(\"hello {name}\");\n}\n\nfn helper() -> u32 {\n    42\n}\n", cx)
}

fn select_all(view: &AnyView, _: &mut Window, cx: &mut App) {
    if let Ok(v) = view.clone().downcast::<FilesView>() {
        v.update(cx, |v, cx| {
            v.select_all_text(cx);
        });
    }
}

fn too_large(_: &mut Window, cx: &mut App) -> AnyView {
    view_with("/r/dump.log", json!({"kind": "too-large", "size": 3_500_000}), cx).into()
}

fn binary(_: &mut Window, cx: &mut App) -> AnyView {
    view_with("/r/app.exe", json!({"kind": "binary", "size": 48_231}), cx).into()
}

fn svg(_: &mut Window, cx: &mut App) -> AnyView {
    let file = std::env::temp_dir().join("orrery-scene-image.svg");
    std::fs::write(&file, "<svg xmlns='http://www.w3.org/2000/svg' width='320' height='200'><rect width='320' height='200' rx='16' fill='#2563eb'/><circle cx='100' cy='100' r='60' fill='#f59e0b' fill-opacity='0.8'/><text x='180' y='110' font-size='32' font-family='Arial' fill='white'>Orrery</text></svg>").expect("svg");
    view_with("/r/logo.svg", json!({"kind": "image", "path": file.to_string_lossy(), "size": 400}), cx).into()
}

fn denied(_: &mut Window, cx: &mut App) -> AnyView {
    let hub = FakeChannels::default().with("ccm:read-file", json!({"kind": "denied"})).with("ccm:list-dir", Value::Null).with("ccm:project-root", Value::Null);
    cx.set_global(ChannelHub(Arc::new(hub)));
    cx.new(|cx| {
        let mut v = FilesView::new("/r/private".into(), Arc::new(SampleFileSource), cx);
        v.open_file("/r/private/notes.txt", None, cx);
        v
    })
    .into()
}

pub fn scenes() -> Vec<Scene> {
    vec![
        Scene::new("win-files-image", image),
        Scene::new("win-files-markdown", markdown),
        Scene::new("win-files-markdown-wide", markdown_wide),
        Scene::new("win-files-select-code", code).then(select_all),
        Scene::new("win-files-select-md", markdown).then(select_all),
        Scene::new("win-files-json", json_tree).then(to_tree),
        Scene::new("win-files-toolarge", too_large),
        Scene::new("win-files-binary", binary),
        Scene::new("win-files-svg", svg),
        Scene::new("win-files-denied", denied),
    ]
}
