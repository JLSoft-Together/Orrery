use core_vm::git_refs::{LogPage, LogQuery, RefsOk};
use gpui::{Entity, Focusable, TestAppContext, VisualTestContext, px, size};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::gitlog::{LogDeps, LogView};
use orrery_win::vm::channels::{ChannelHub, Channels, Reply};
use orrery_win::vm::git_log::{GitLogSource, LogDiff, parse_refs};
use orrery_win::vm::git_log_sample::{SampleGitLogSource, sample_hash};
use orrery_win::vm::git_remote;
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::PrefsStore;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

pub const ROOT: &str = "/r/app";

pub struct Src(pub SampleGitLogSource);

impl GitLogSource for Src {
    fn refs(&self, root: &str) -> Result<RefsOk, String> {
        let h = sample_hash;
        parse_refs(json!({
            "ok": true, "root": root, "me": "Ada Lovelace",
            "head": { "branch": "main", "hash": h(0) },
            "local": [
                { "ref": "refs/heads/feat/a", "name": "feat/a", "hash": h(4), "upstream": "origin/feat/a", "ahead": 2, "behind": 1 },
                { "ref": "refs/heads/main", "name": "main", "hash": h(0) },
            ],
            "remotes": [{ "name": "origin", "refs": [{ "ref": "refs/remotes/origin/main", "name": "origin/main", "hash": h(0) }] }],
            "tags": [{ "ref": "refs/tags/v1.0", "name": "v1.0", "hash": h(900) }],
        }))
    }

    fn page(&self, root: &str, query: &LogQuery) -> Result<LogPage, String> {
        self.0.page(root, query)
    }

    fn commit(&self, root: &str, hash: &str) -> Value {
        self.0.commit(root, hash)
    }

    fn contains(&self, root: &str, hash: &str) -> Result<Vec<String>, String> {
        self.0.contains(root, hash)
    }

    fn diff(&self, root: &str, hash: &str, path: &str, orig: Option<&str>) -> Result<LogDiff, String> {
        self.0.diff(root, hash, path, orig)
    }
}

#[derive(Default)]
pub struct Hub {
    calls: Mutex<Vec<(String, Value)>>,
    set: Mutex<HashMap<String, Value>>,
}

impl Hub {
    pub fn reply(&self, channel: &str, v: Value) {
        self.set.lock().insert(channel.to_owned(), v);
    }

    pub fn of(&self, channel: &str) -> Vec<Value> {
        self.calls.lock().iter().filter(|(c, _)| c == channel).map(|(_, a)| a.clone()).collect()
    }

    pub fn stash_ops(&self) -> Vec<(String, String)> {
        let text = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_owned();
        self.of(git_remote::STASH).iter().map(|a| (text(a, "op"), text(a, "hash"))).filter(|(o, _)| o != "list").collect()
    }
}

fn preview(a: &Value, head: Value) -> Value {
    let commits: Vec<Value> = (0..3).map(|i| json!({ "hash": sample_hash(i), "subject": format!("Change {i}") })).collect();
    let local = a["ref"].as_str().unwrap_or_default().trim_start_matches("refs/heads/");
    json!({ "ok": true, "head": head, "local": local, "remotes": ["fork", "origin"], "remote": a["remote"].as_str().unwrap_or("origin"), "branch": a["branch"].as_str().unwrap_or(local),
        "upstream": false, "hasUpstream": false, "exists": false, "commits": commits, "more": false })
}

impl Channels for Hub {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        let arg = args.first().cloned().unwrap_or(Value::Null);
        self.calls.lock().push((channel.to_owned(), arg.clone()));
        if let Some(v) = self.set.lock().get(channel).filter(|_| arg["op"] != "list") {
            return Ok(v.clone());
        }
        Ok(match channel {
            git_remote::PUSH_PREVIEW => preview(&arg, self.set.lock().get("head").cloned().unwrap_or_else(|| json!(sample_hash(0)))),
            git_remote::STASH if arg["op"] == "list" => self.set.lock().get("stashes").cloned().unwrap_or_else(|| json!({ "ok": true, "stashes": [
                { "hash": "aaa", "index": 0, "time": 1_765_000_000, "untracked": true, "branch": "main", "message": "On main: first" },
                { "hash": "bbb", "index": 1, "time": 1_764_000_000, "untracked": false, "branch": "feat/a", "message": "On feat/a: second" },
            ] })),
            git_remote::REPO_ACCOUNT => json!({ "github": true, "owner": "o", "repo": "r", "choice": "auto", "account": { "id": "1", "login": "ada" }, "access": "read" }),
            git_remote::ACCOUNTS => json!({ "ok": true, "accounts": [{ "id": "1", "login": "ada" }, { "id": "2", "login": "bob" }] }),
            git_remote::REPO_ACCOUNT_SET => json!(true),
            _ => json!({ "ok": true }),
        })
    }
}

pub struct Rig<'a> {
    pub view: Entity<LogView>,
    pub hub: Arc<Hub>,
    pub watcher: Arc<ManualWatcher>,
    pub cx: &'a mut VisualTestContext,
}

pub fn mount(cx: &mut TestAppContext) -> Rig<'_> {
    let hub = Arc::new(Hub::default());
    let shared: Arc<dyn Channels> = hub.clone();
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
        cx.set_global(ChannelHub(shared));
    });
    let watcher = Arc::new(ManualWatcher::default());
    let deps = LogDeps { src: Arc::new(Src(SampleGitLogSource::with_total(1200))), watcher: watcher.clone() };
    let (view, vcx) = cx.add_window_view(move |_, cx| LogView::new(ROOT.into(), deps, cx));
    vcx.simulate_resize(size(px(1200.0), px(860.0)));
    let mut r = Rig { view, hub, watcher, cx: vcx };
    r.settle();
    r.view.update_in(r.cx, |v, window, cx| {
        let h = v.focus_handle(cx);
        window.focus(&h, cx);
    });
    r.settle();
    r
}

impl Rig<'_> {
    pub fn draw(&mut self) {
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
    }

    pub fn settle(&mut self) {
        for _ in 0..2 {
            self.cx.run_until_parked();
            self.cx.executor().advance_clock(Duration::from_millis(400));
            self.cx.run_until_parked();
            self.draw();
        }
        self.cx.run_until_parked();
    }

    pub fn keys(&mut self, keys: &str) {
        for k in keys.split(' ') {
            self.cx.simulate_keystrokes(k);
            self.draw();
        }
        self.settle();
    }

    pub fn read<T>(&mut self, f: impl FnOnce(&LogView, &gpui::App) -> T) -> T {
        self.view.read_with(self.cx, f)
    }

    pub fn act(&mut self, f: impl FnOnce(&mut LogView, &mut gpui::Window, &mut gpui::Context<LogView>)) {
        self.view.update_in(self.cx, f);
    }

    pub fn focus_ref(&mut self, id: &str) {
        self.act(|v, _, cx| {
            let ix = v.refs_rows().iter().position(|r| r.id() == id).unwrap_or_else(|| panic!("no row {id}"));
            v.focus_ref(ix, cx);
        });
        self.settle();
    }

    pub fn branch(&mut self) -> Option<String> {
        self.read(|v, _| v.state().filters.branch.clone())
    }

    pub fn notice(&mut self) -> Option<(String, bool)> {
        self.read(|v, _| v.notice().map(|n| (n.text.to_string(), n.failed)))
    }
}
