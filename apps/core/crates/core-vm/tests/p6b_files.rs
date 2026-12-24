use core_vm::explorer::changes::{ChangesScheduler, SchedulerAction as A, TriggerKind};
use core_vm::explorer::entry_name::{check_entry_name, EntryNameProblem as P};
use core_vm::explorer::menu::{explorer_key, explorer_menu, is_run_config_path, is_runnable_row, risk_hint_key, CompareCtx, ComparePick, DiskCtx, ExplorerKey, ExplorerMenuCtx, ExplorerMenuEntry, ExplorerMenuItem, KeyInput};
use core_vm::explorer::tree::TreeRow;
use core_vm::file_icons::{file_icon, file_icon_name, folder_icon, folder_icon_name, open_directories};
use core_vm::file_links::find::{file_url_to_path, find_links, is_loopback_url, join_path, osc_link_uri, resolve_link, LinkTarget};
use core_vm::file_links::wrap::{breaks_inside_url, in_links, in_links_at_edge, join_wrapped_links, RowInfo};

fn file(path: &str, line: Option<u64>, col: Option<u64>) -> LinkTarget {
    LinkTarget::File { path: path.into(), line, col }
}

fn targets(text: &str) -> Vec<LinkTarget> {
    find_links(text).into_iter().map(|l| l.target).collect()
}

fn url(u: &str) -> LinkTarget {
    LinkTarget::Url { url: u.into() }
}

#[test]
fn links_absolute_and_relative() {
    assert_eq!(targets("error at C:\\work\\app\\src\\main.ts:42:7 here"), [file("C:\\work\\app\\src\\main.ts", Some(42), Some(7))]);
    assert_eq!(targets("see /home/me/site/index.html."), [file("/home/me/site/index.html", None, None)]);
    assert_eq!(targets("D:/x/y.vue:10"), [file("D:/x/y.vue", Some(10), None)]);
    assert_eq!(targets("Wrote src/components/App.vue"), [file("src/components/App.vue", None, None)]);
    assert_eq!(targets("./dist/index.html"), [file("./dist/index.html", None, None)]);
    assert_eq!(targets("src/a.ts(12,5): error TS2322"), [file("src/a.ts", Some(12), Some(5))]);
    assert_eq!(targets("Updated package.json and README.md").len(), 2);
}

#[test]
fn links_leave_prose_alone() {
    assert!(find_links("e.g. version 1.2.3 on example.com").is_empty());
    assert!(find_links("Agent.model is node_modules/foo").is_empty());
    assert!(find_links("ratio 3/4 and a/b").is_empty());
}

#[test]
fn links_urls() {
    assert_eq!(targets("via https://github.com/a/b.js."), [url("https://github.com/a/b.js")]);
    assert_eq!(targets("(see https://www.figma.com/oauth?client_id=x&state=y)"), [url("https://www.figma.com/oauth?client_id=x&state=y")]);
    assert_eq!(targets("│ http://example.com/a │"), [url("http://example.com/a")]);
    assert_eq!(targets("Local: http://localhost:5173/, network off"), [url("http://localhost:5173/")]);
    assert_eq!(targets("(open http://127.0.0.1:8080/app?x=1)"), [url("http://127.0.0.1:8080/app?x=1")]);
    assert_eq!(targets("file:///C:/work/a%20b/index.html"), [file("C:/work/a b/index.html", None, None)]);
}

#[test]
fn links_offsets_include_line_suffix() {
    let text = "  src/x.ts:9 ok";
    let l = &find_links(text)[0];
    assert_eq!(&text[l.start..l.end], "src/x.ts:9");
    let l = &find_links("é src/x.ts ok")[0];
    assert_eq!((l.start, l.end), (2, 10));
}

#[test]
fn path_helpers() {
    assert_eq!(join_path("C:\\work\\app", "./src/../dist/index.html"), "C:\\work\\app\\dist\\index.html");
    assert_eq!(join_path("/home/me/app", "src/a.ts"), "/home/me/app/src/a.ts");
    let rel = &find_links("src/a.ts:3")[0];
    assert_eq!(resolve_link(rel, Some("/p")), Some(file("/p/src/a.ts", Some(3), None)));
    assert_eq!(resolve_link(rel, None), None);
    let u = &find_links("http://localhost:3000")[0];
    assert_eq!(resolve_link(u, None), Some(url("http://localhost:3000")));
    assert_eq!(file_url_to_path("file:///home/me/a.html").as_deref(), Some("/home/me/a.html"));
    assert_eq!(file_url_to_path("https://x"), None);
    assert_eq!(file_url_to_path("file://server/share/a.txt").as_deref(), Some("//server/share/a.txt"));
    assert_eq!(file_url_to_path("file:///a/%zz"), None);
}

#[test]
fn osc_and_loopback() {
    assert_eq!(osc_link_uri(";https://figma.com/oauth?x=1").as_deref(), Some("https://figma.com/oauth?x=1"));
    assert_eq!(osc_link_uri("id=a1;https://a.b/c;d").as_deref(), Some("https://a.b/c;d"));
    assert_eq!(osc_link_uri(";"), None);
    assert_eq!(osc_link_uri(""), None);
    assert!(is_loopback_url("http://localhost:5173/"));
    assert!(is_loopback_url("http://127.0.0.1:8080/x"));
    assert!(is_loopback_url("http://[::1]:3000"));
    assert!(!is_loopback_url("https://www.figma.com/oauth"));
    assert!(!is_loopback_url("https://localhost.evil.com/"));
    assert!(!is_loopback_url("not a url"));
}

const URI: &str = "https://www.figma.com/oauth?client_id=abc123&redirect_uri=http%3A%2F%2Flocalhost%3A5555%2Fcallback&state=xyz";

fn uris() -> Vec<String> {
    vec![URI.to_string()]
}

#[test]
fn wrapped_links_join() {
    let u = uris();
    let join = |b: &str, a: &str, _| in_links(&u, b, a);
    let sel = format!("{}\n  {}\r\n  {}", &URI[..40], &URI[40..80], &URI[80..]);
    assert_eq!(join_wrapped_links(&sel, &join), URI);
    let sel = format!("copy this URL manually\n  {}\n  {}\nPress Enter", &URI[..50], &URI[50..]);
    assert_eq!(join_wrapped_links(&sel, &join), format!("copy this URL manually\n  {URI}\nPress Enter"));
    let sel = format!("│ {} │\n│ {}        │", &URI[..50], &URI[50..]);
    assert_eq!(join_wrapped_links(&sel, &join), format!("│ {URI}        │"));
}

#[test]
fn wrapped_links_predicate_and_keep() {
    let seen = std::cell::RefCell::new(Vec::new());
    let out = join_wrapped_links("a\nb\r\nc", &|_, _, i| {
        seen.borrow_mut().push(i);
        i == 1
    });
    assert_eq!(out, "a\nbc");
    assert_eq!(*seen.borrow(), [0, 1]);
    let (a, b) = ("https://a.dev/one", "https://a.dev/two");
    let both = vec![a.to_string(), b.to_string()];
    assert_eq!(join_wrapped_links(&format!("{a}\n{b}"), &|x, y, _| in_links(&both, x, y)), format!("{a}\n{b}"));
    let none: Vec<String> = Vec::new();
    let split = format!("{}\n{}", &URI[..40], &URI[40..]);
    assert_eq!(join_wrapped_links(&split, &|x, y, _| in_links(&none, x, y)), split);
    assert_eq!(join_wrapped_links("one\ntwo", &|x, y, _| in_links(&uris(), x, y)), "one\ntwo");
}

#[test]
fn osc_uris_do_not_join_unrelated_short_lines() {
    let u = vec!["http://localhost:4312/".to_string(), "https://a.dev/src/index.html".to_string()];
    let join = |b: &str, a: &str, _| in_links(&u, b, a);
    assert_eq!(join_wrapped_links("1\n2\n3", &join), "1\n2\n3");
    assert_eq!(join_wrapped_links("look in\ndex.html now", &join), "look in\ndex.html now");
    assert!(in_links(&u, "(http://local", "host:4312/"));
    assert!(in_links(&u, "a.dev/src/index.h", "tml"));
    assert!(!in_links(&u, "dev/src/index.h", "tml"));
    assert!(in_links_at_edge(&u, "https://a.dev/src/", "index.html", 18, 20));
    assert!(!in_links_at_edge(&u, "https://a.dev/src/", "index.html", 18, 80));
}

#[test]
fn url_trailing_paren_kept_only_when_balanced() {
    let w = "https://en.wikipedia.org/wiki/Rust_(programming_language)";
    assert_eq!(targets(&format!("(xem {w})")), [url(w)]);
    assert_eq!(targets("(see https://a.dev/x)"), [url("https://a.dev/x")]);
    assert_eq!(targets("((https://a.dev/x))"), [url("https://a.dev/x")]);
}

fn screen(lines: &[String]) -> impl Fn(i64) -> Option<RowInfo> {
    let rows: Vec<RowInfo> = lines
        .iter()
        .map(|l| {
            let wrapped = l.starts_with('~');
            let text = if wrapped { l[1..].to_string() } else { l.clone() };
            let end = text.trim_end_matches(|c: char| c.is_whitespace() || ('\u{2500}'..='\u{257f}').contains(&c)).chars().count();
            RowInfo { text, end, wrapped }
        })
        .collect();
    move |y| usize::try_from(y).ok().and_then(|i| rows.get(i).cloned())
}

fn rows(a: &[&str]) -> impl Fn(i64) -> Option<RowInfo> {
    screen(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

const PLAIN: &str = "https://example.com/oauth?client_id=abcdefghij&state=0123456789";

#[test]
fn breaks_inside_plain_urls() {
    let r = rows(&[&format!("  {}", &PLAIN[..38]), &format!("  {}", &PLAIN[38..]), "Press Enter"]);
    assert!(breaks_inside_url(&r, 0, 40));
    assert!(!breaks_inside_url(&r, 1, 40));
    let long = format!("{PLAIN}&more={}", "x".repeat(60));
    let tail = &long[105..];
    let r = rows(&[&format!("│ {} │", &long[..35]), &format!("│ {} │", &long[35..70]), &format!("│ {} │", &long[70..105]), &format!("│ {tail}{} │", " ".repeat(35 - tail.len()))]);
    assert!([0, 1, 2].iter().all(|y| breaks_inside_url(&r, *y, 40)));
    let long = format!("{PLAIN}&tail={}", "y".repeat(30));
    let r = rows(&[&long[..40], &format!("~{}", &long[40..78]), &format!("  {}", &long[78..])]);
    assert!(breaks_inside_url(&r, 1, 40));
}

#[test]
fn breaks_inside_url_rejects() {
    assert!(!breaks_inside_url(&rows(&[&format!("  {}", &PLAIN[..20]), &format!("  {}", &PLAIN[20..])]), 0, 40));
    assert!(!breaks_inside_url(&rows(&["this sentence is long enough to reach the", "edge of the row"]), 0, 40));
    assert!(!breaks_inside_url(&rows(&[&format!("  {}", &PLAIN[..38]), "  https://other.dev/"]), 0, 40));
    assert!(!breaks_inside_url(&rows(&[&format!("  {}", &PLAIN[..38]), ""]), 0, 40));
    assert!(!breaks_inside_url(&rows(&[&"x".repeat(39), &"y".repeat(10)]), 0, 40));
}

fn tree_row(f: impl FnOnce(&mut TreeRow)) -> TreeRow {
    let mut r = TreeRow { path: "C:\\r\\a.ts".into(), name: "a.ts".into(), directory: false, depth: 1, expanded: false, out_of_root: false };
    f(&mut r);
    r
}

fn ctx() -> ExplorerMenuCtx {
    ExplorerMenuCtx { repo: true, changed: true, ..ExplorerMenuCtx::default() }
}

fn ids(e: &[ExplorerMenuEntry]) -> Vec<String> {
    e.iter().map(|x| if let ExplorerMenuEntry::Item(i) = x { i.id.clone() } else { "-".into() }).collect()
}

fn find<'a>(e: &'a [ExplorerMenuEntry], id: &str) -> Option<&'a ExplorerMenuItem> {
    fn walk<'a>(i: &'a ExplorerMenuItem, id: &str) -> Option<&'a ExplorerMenuItem> {
        if i.id == id {
            return Some(i);
        }
        i.children.iter().find_map(|c| walk(c, id))
    }
    e.iter().find_map(|x| if let ExplorerMenuEntry::Item(i) = x { walk(i, id) } else { None })
}

#[test]
fn menu_base_set_and_root() {
    assert_eq!(ids(&explorer_menu(&tree_row(|_| {}), &ctx())), ["new", "-", "copy-ref", "-", "rename", "trash", "-", "open-split", "open-in", "-", "git", "-", "reload"]);
    let root = explorer_menu(&tree_row(|r| (r.depth, r.directory) = (0, true)), &ctx());
    assert!(find(&root, "rename").unwrap().disabled && find(&root, "trash").unwrap().disabled);
    assert!(find(&explorer_menu(&tree_row(|r| r.directory = true), &ctx()), "open-split").unwrap().disabled);
    let no_diff = ExplorerMenuCtx { changed: false, ..ctx() };
    assert!(find(&explorer_menu(&tree_row(|_| {}), &no_diff), "show-diff").unwrap().disabled);
    assert!(!ids(&explorer_menu(&tree_row(|_| {}), &ExplorerMenuCtx { repo: false, ..ctx() })).contains(&"git".to_string()));
}

#[test]
fn menu_platform_labels() {
    let mac = ExplorerMenuCtx { mac: true, ..ctx() };
    let m = explorer_menu(&tree_row(|_| {}), &mac);
    assert_eq!(find(&m, "reveal").unwrap().label_key, "workspace.explorer.menu.finder");
    assert_eq!(find(&m, "trash").unwrap().shortcut.as_deref(), Some("⌘⌫"));
    assert_eq!(find(&explorer_menu(&tree_row(|_| {}), &ctx()), "trash").unwrap().shortcut.as_deref(), Some("Delete"));
}

#[test]
fn menu_disk_run_hints() {
    let both = ExplorerMenuCtx { disk: Some(DiskCtx { open: true, clean: true, movable: false }), ..ctx() };
    let dir = tree_row(|r| r.directory = true);
    assert!(ids(&explorer_menu(&dir, &both)).contains(&"disk-open".to_string()));
    assert!(!ids(&explorer_menu(&tree_row(|_| {}), &both)).contains(&"disk-open".to_string()));
    assert!(!ids(&explorer_menu(&tree_row(|r| (r.directory, r.out_of_root) = (true, true)), &both)).contains(&"disk-clean".to_string()));
    let mv = ExplorerMenuCtx { disk: Some(DiskCtx { open: false, clean: false, movable: true }), ..ctx() };
    assert!(ids(&explorer_menu(&dir, &mv)).contains(&"disk-move".to_string()));
    assert!(!ids(&explorer_menu(&tree_row(|r| (r.directory, r.depth) = (true, 0)), &mv)).contains(&"disk-move".to_string()));
    let run = ExplorerMenuCtx { run: true, ..ctx() };
    assert!(ids(&explorer_menu(&tree_row(|r| r.name = "pubspec.yaml".into()), &run)).contains(&"run".to_string()));
    assert!(!ids(&explorer_menu(&tree_row(|_| {}), &run)).contains(&"run".to_string()));
    let cfg = explorer_menu(&tree_row(|r| (r.path, r.name) = ("C:\\r\\.agent-monitor\\run\\app.json".into(), "app.json".into())), &ctx());
    assert_eq!(find(&cfg, "rename").unwrap().hint_key.as_deref(), Some("workspace.explorer.menu.runConfigHint"));
    assert!(!find(&cfg, "trash").unwrap().disabled);
    assert!(find(&explorer_menu(&tree_row(|_| {}), &ctx()), "rename").unwrap().hint_key.is_none());
}

#[test]
fn menu_compare() {
    let pick = |name: &str, is_self: bool| ExplorerMenuCtx { repo: false, compare: Some(CompareCtx { selected: Some(ComparePick { path: "C:\\r\\b.ts".into(), name: name.into() }), is_self }), ..ctx() };
    let none = ExplorerMenuCtx { repo: false, compare: Some(CompareCtx { selected: None, is_self: false }), ..ctx() };
    let ids_none = ids(&explorer_menu(&tree_row(|_| {}), &none));
    assert_eq!(ids_none[ids_none.len() - 5..], ["-", "compare-select", "compare-clipboard", "-", "reload"]);
    let other = explorer_menu(&tree_row(|_| {}), &pick("b.ts", false));
    assert_eq!(find(&other, "compare-with").unwrap().name_param.as_deref(), Some("b.ts"));
    let own = ids(&explorer_menu(&tree_row(|_| {}), &pick("a.ts", true)));
    assert!(own.contains(&"compare-clear".to_string()) && !own.contains(&"compare-with".to_string()));
    assert!(!ids(&explorer_menu(&tree_row(|r| r.directory = true), &none)).contains(&"compare-select".to_string()));
    assert!(!ids(&explorer_menu(&tree_row(|_| {}), &ctx())).contains(&"compare-clipboard".to_string()));
}

#[test]
fn menu_git_hints_and_helpers() {
    let git = explorer_menu(&tree_row(|r| (r.path, r.name, r.directory) = ("C:\\r\\.git".into(), ".git".into(), true)), &ctx());
    assert_eq!(find(&git, "trash").unwrap().hint_key.as_deref(), Some("workspace.explorer.menu.gitHint"));
    assert_eq!(risk_hint_key("/r/.git/HEAD").as_deref(), Some("workspace.explorer.menu.gitHint"));
    assert_eq!(risk_hint_key("/r/.gitignore"), None);
    assert_eq!(risk_hint_key("/r/.github/workflows/a.yml"), None);
    assert_eq!(risk_hint_key("/r/.agent-monitor/run/a.json").as_deref(), Some("workspace.explorer.menu.runConfigHint"));
    assert!(is_runnable_row(&tree_row(|r| (r.name, r.depth) = ("build.gradle.kts".into(), 2))));
    assert!(is_runnable_row(&tree_row(|r| (r.name, r.depth) = ("Settings.gradle".into(), 2))));
    assert!(!is_runnable_row(&tree_row(|r| (r.name, r.depth) = ("main.dart".into(), 2))));
    assert!(!is_runnable_row(&tree_row(|r| (r.name, r.directory, r.depth, r.out_of_root) = ("link".into(), true, 2, true))));
    assert!(is_run_config_path("/r/.agent-monitor/run/a.json") && is_run_config_path("C:\\r\\.agent-monitor\\run") && is_run_config_path("C:\\r\\.agent-monitor"));
    assert!(!is_run_config_path("/r/.agent-monitor/runner.json") && !is_run_config_path("/r/src/run/a.json"));
}

#[test]
fn menu_serializes_for_hosts() {
    let json = serde_json::to_value(explorer_menu(&tree_row(|_| {}), &ctx())).unwrap();
    assert_eq!(json[1], serde_json::json!({ "separator": true }));
    assert_eq!(json[0]["labelKey"], "workspace.explorer.menu.new");
    assert_eq!(json[0]["children"][0]["id"], "new-file");
}

#[test]
fn explorer_keys() {
    let k = |key: &'static str, shift: bool, meta: bool| KeyInput { key, shift, ctrl: false, meta, alt: false };
    assert_eq!(explorer_key(&k("F6", true, false), false), Some(ExplorerKey::Rename));
    assert_eq!(explorer_key(&k("Delete", false, false), false), Some(ExplorerKey::Trash));
    assert_eq!(explorer_key(&k("Backspace", false, true), true), Some(ExplorerKey::Trash));
    assert_eq!(explorer_key(&k("Delete", false, false), true), None);
    assert_eq!(explorer_key(&k("Enter", true, false), false), Some(ExplorerKey::OpenSplit));
    assert_eq!(explorer_key(&k("ContextMenu", false, false), false), Some(ExplorerKey::Menu));
    assert_eq!(explorer_key(&k("F10", true, false), false), Some(ExplorerKey::Menu));
    assert_eq!(explorer_key(&k("Enter", false, false), false), None);
}

#[test]
fn entry_names() {
    let cases: [(&str, Option<P>); 17] = [
        ("README.md", None),
        (".github", None),
        ("", Some(P::Empty)),
        (" a", Some(P::Space)),
        ("a\tb", Some(P::Control)),
        ("a/b", Some(P::Separator)),
        ("a:b", Some(P::Character)),
        ("what?.md", Some(P::Character)),
        ("a|b*", Some(P::Character)),
        ("a ", Some(P::Space)),
        ("..", Some(P::Reserved)),
        ("a.", Some(P::Dot)),
        ("CON.txt", Some(P::Device)),
        ("com9", Some(P::Device)),
        ("COM10", None),
        ("あ", None),
        ("nul", Some(P::Device)),
    ];
    for (name, reason) in cases {
        let r = check_entry_name(name);
        assert_eq!(if r.ok { None } else { r.reason }, reason, "{name:?}");
    }
    assert_eq!(check_entry_name(&"a".repeat(256)).reason, Some(P::Long));
    assert_eq!(check_entry_name(&"あ".repeat(128)).reason, Some(P::Long));
    assert!(check_entry_name(&"a".repeat(255)).ok);
    assert_eq!(serde_json::to_value(check_entry_name("")).unwrap(), serde_json::json!({ "ok": false, "reason": "empty" }));
}

#[test]
fn scheduler_debounce_and_spacing() {
    let mut s = ChangesScheduler::new();
    assert!(s.trigger(TriggerKind::Watch, 0.0).is_empty());
    assert_eq!(s.set_active(true, 0.0), [A::StartRead]);
    assert!(s.read_settled(0.0).is_empty());
    assert_eq!(s.trigger(TriggerKind::Watch, 0.0), [A::ArmTimer(1000.0)]);
    assert_eq!(s.timer_fired(200.0), [A::ArmTimer(800.0)]);
    assert_eq!(s.timer_fired(1100.0), [A::StartRead]);
    assert!(s.read_settled(1100.0).is_empty());
    assert_eq!(s.trigger(TriggerKind::Refresh, 1100.0), [A::StartRead]);
    assert_eq!(s.set_active(false, 1100.0), []);
    assert!(s.trigger(TriggerKind::Refresh, 1100.0).is_empty());
}

#[test]
fn scheduler_burst_max_wait_and_in_flight() {
    let mut s = ChangesScheduler::new();
    s.set_active(true, 0.0);
    s.read_settled(0.0);
    s.trigger(TriggerKind::Watch, 5000.0);
    assert_eq!(s.timer_fired(5000.0), [A::ArmTimer(150.0)]);
    assert_eq!(s.trigger(TriggerKind::Watch, 5100.0), [A::CancelTimer, A::ArmTimer(150.0)]);
    assert_eq!(s.trigger(TriggerKind::Watch, 5900.0), [A::CancelTimer, A::ArmTimer(100.0)]);
    assert_eq!(s.timer_fired(6000.0), [A::StartRead]);
    assert!(s.trigger(TriggerKind::Focus, 6010.0).is_empty());
    assert_eq!(s.read_settled(6500.0), [A::StartRead]);
    assert_eq!(s.dispose(), []);
}

#[test]
fn icon_names() {
    let at = |rel: &str| format!("C:\\work\\proj\\{}", rel.replace('/', "\\"));
    let cases = [
        ("package.json", "npm"),
        ("package-lock.json", "npmlock"),
        ("tsconfig.json", "tsconfig"),
        ("vitest.config.ts", "vitest"),
        ("foo.test.ts", "testts"),
        ("README.md", "readme"),
        ("LICENSE", "license"),
        ("LICENSE.txt", "license"),
        ("foo.vue", "vue"),
        ("foo.ts", "typeScript"),
        ("Dockerfile", "docker"),
        (".env", "envs"),
        (".gitignore", "gitignore"),
        ("build.gradle.kts", "gradlekts"),
        ("Package.JSON", "npm"),
        ("foo.xyz", "default"),
    ];
    for (name, icon) in cases {
        assert_eq!(file_icon_name(name, &at(name)), icon, "{name}");
    }
    assert_eq!(file_icon_name("a.go", &at("tests/a.go")), "testgofiles");
    assert_eq!(file_icon_name("a.go", &at("cmd/a.go")), "go");
    for (name, icon) in [("src", "src"), ("test", "tests"), ("__tests__", "tests"), (".github", "github"), ("docs", "docs"), ("zzz", "folder")] {
        assert_eq!(folder_icon_name(name), icon, "{name}");
    }
}

#[test]
fn icon_urls_and_open_dirs() {
    let p = "C:\\work\\proj\\README.md";
    assert_eq!(file_icon("README.md", p, false).src, "/file-icons/files/readme.svg");
    assert_eq!(file_icon("README.md", p, true).src, "/file-icons/files/readme_dark.svg");
    let ig = file_icon(".gitignore", "C:\\work\\proj\\.gitignore", true);
    assert_eq!((ig.src.as_str(), ig.themed), ("/file-icons/files/gitignore.svg", true));
    let z = folder_icon("zzz", false);
    assert_eq!((z.src.as_str(), z.themed), ("/file-icons/folders/folder.svg", true));
    let s = folder_icon("src", true);
    assert_eq!((s.src.as_str(), s.themed), ("/file-icons/foldersOpen/src.svg", false));
    let dirs = open_directories(["C:\\work\\proj\\src\\lib\\a.ts", "C:\\work\\proj\\docs\\b.md"], |p| p.to_lowercase());
    let want: Vec<String> = ["c:", "c:\\work", "c:\\work\\proj", "c:\\work\\proj\\docs", "c:\\work\\proj\\src", "c:\\work\\proj\\src\\lib"].iter().map(|s| s.to_string()).collect();
    assert_eq!(dirs.into_iter().collect::<Vec<_>>(), want);
}
