use std::collections::{BTreeSet, VecDeque};

use core_vm::git_refs::{
    check_branch_name, expandable_ids, graph_mode, has_filters, label_text, parse_decorations, push_args, read_favorites, read_refs_view, ref_tree, to_query, write_favorites, write_refs_view,
    LocalRef, LogCmd, LogCommit, LogFilters, LogPage, LogState, RefLabel, RefTreeOpts, RefsOk, RefsView,
};
use core_vm::git_view::same_path;
use serde_json::{json, Map, Value};

use super::support::{arg, opt_arg, val, Env, Outcome};

type R = Result<Value, String>;

fn s(args: &[Value], i: usize) -> Result<String, String> {
    arg::<String>(args, i)
}

fn refs_mod(f: &str, args: &[Value]) -> Option<R> {
    let opts = |i: usize| -> Result<RefTreeOpts, String> { Ok(opt_arg::<RefTreeOpts>(args, i)?.unwrap_or_default()) };
    let r = match f {
        "parseDecorations" => s(args, 0).and_then(|d| val(parse_decorations(&d, &arg::<Vec<String>>(args, 1)?))),
        "labelText" => arg::<RefLabel>(args, 0).map(|l| json!(label_text(&l))),
        "refTree" => arg::<RefsOk>(args, 0).and_then(|refs| {
            let collapsed: BTreeSet<String> = opt_arg::<Vec<String>>(args, 2)?.unwrap_or_default().into_iter().collect();
            val(ref_tree(&refs, &s(args, 1)?, &collapsed, &opts(3)?))
        }),
        "expandableIds" => arg::<RefsOk>(args, 0).and_then(|refs| val(expandable_ids(&refs, &opts(1)?))),
        _ => return None,
    };
    Some(r)
}

fn query_mod(f: &str, args: &[Value], env: &Env) -> Option<R> {
    let zone = |ms: i64| env.offset_min(ms);
    let r = match f {
        "toQuery" => arg::<LogFilters>(args, 0).and_then(|fl| {
            let now = args.get(1).and_then(Value::as_f64).unwrap_or(0.0) as i64;
            let skip = args.get(2).and_then(Value::as_i64).unwrap_or(0);
            val(to_query(&fl, now, skip, &zone))
        }),
        "graphMode" => arg::<LogFilters>(args, 0).and_then(|fl| val(graph_mode(&fl))),
        "hasFilters" => arg::<LogFilters>(args, 0).map(|fl| json!(has_filters(&fl))),
        _ => return None,
    };
    Some(r)
}

fn prefs_mod(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "readFavoritesFrom" => opt_arg::<String>(args, 0).and_then(|raw| {
            let local = arg::<Vec<LocalRef>>(args, 2)?;
            val(read_favorites(raw.as_deref(), &s(args, 1)?, &local, false).into_iter().collect::<Vec<_>>())
        }),
        "writeFavoritesTo" => opt_arg::<String>(args, 0).and_then(|raw| Ok(json!(write_favorites(raw.as_deref(), &s(args, 1)?, &arg::<Vec<String>>(args, 2)?, false)))),
        "readRefsViewFrom" => opt_arg::<String>(args, 0).and_then(|raw| val(read_refs_view(raw.as_deref()))),
        "writeRefsViewTo" => arg::<RefsView>(args, 0).map(|v| json!(write_refs_view(v))),
        _ => return None,
    };
    Some(r)
}

fn branch_mod(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "checkBranchName" => Ok(match check_branch_name(args.first().and_then(Value::as_str)) {
            Ok(()) => json!({ "ok": true }),
            Err(p) => json!({ "ok": false, "reason": p }),
        }),
        "pushArgs" => s(args, 0).and_then(|l| val(push_args(&l, &s(args, 1)?, &s(args, 2)?, args.get(3).and_then(Value::as_bool).unwrap_or(false)))),
        _ => return None,
    };
    Some(r)
}

struct Server {
    refs: Value,
    total: usize,
    size: usize,
    detail_fail: Vec<String>,
    fail: usize,
    refs_fail: Option<String>,
    hold: bool,
}

fn commit_at(i: usize) -> LogCommit {
    let author = match i % 3 {
        1 => "Bo",
        2 => "Émile",
        _ => "Ann",
    };
    LogCommit { hash: format!("h{i}"), parents: vec![format!("h{}", i + 1)], author: author.into(), email: String::new(), time: 0, refs: String::new(), subject: format!("c{i}") }
}

impl Server {
    fn page(&self, q: &Value) -> Result<LogPage, String> {
        let author = q.get("author").and_then(Value::as_str).filter(|a| !a.is_empty());
        let text = q.get("text").and_then(Value::as_str).filter(|a| !a.is_empty());
        let skip = q.get("skip").and_then(Value::as_u64).unwrap_or(0) as usize;
        let all: Vec<LogCommit> = (0..self.total).map(commit_at).filter(|c| author.is_none_or(|a| c.author == a) && text.is_none_or(|t| c.subject.contains(t))).collect();
        let list: Vec<LogCommit> = all.iter().skip(skip).take(self.size).cloned().collect();
        Ok(LogPage { commits: list, more: skip + self.size < all.len(), injected: None })
    }
}

struct Sim {
    st: LogState,
    srv: Server,
    queue: VecDeque<LogCmd>,
    calls: Vec<Value>,
    debounce: bool,
    held: Option<(u64, bool, Result<LogPage, String>)>,
    now: i64,
    active: bool,
    cwd: String,
}

impl Sim {
    fn push(&mut self, cmds: Vec<LogCmd>) {
        self.queue.extend(cmds);
    }

    fn pump(&mut self) {
        let zone = |_: i64| 0;
        loop {
            while let Some(cmd) = self.queue.pop_front() {
                let next = match cmd {
                    LogCmd::Refs { run, path } => {
                        self.calls.push(json!(["refs", path]));
                        let reply = match &self.srv.refs_fail {
                            Some(e) => Err(e.clone()),
                            None => serde_json::from_value::<RefsOk>(self.srv.refs.clone()).map_err(|e| e.to_string()),
                        };
                        self.st.on_refs(run, reply, self.now, &zone)
                    }
                    LogCmd::Page { run, root, query, append } => {
                        let q = serde_json::to_value(&query).unwrap_or(Value::Null);
                        self.calls.push(json!(["page", root, q]));
                        let reply = if self.srv.fail > 0 {
                            self.srv.fail -= 1;
                            Err("failed".to_string())
                        } else {
                            self.srv.page(&q)
                        };
                        if self.srv.hold {
                            self.srv.hold = false;
                            self.held = Some((run, append, reply));
                            Vec::new()
                        } else {
                            self.st.on_page(run, append, reply, self.now, &zone)
                        }
                    }
                    LogCmd::Commit { run, root, hash } => {
                        self.calls.push(json!(["commit", root, hash]));
                        let reply = if self.srv.detail_fail.contains(&hash) { json!({ "ok": false, "error": "unavailable" }) } else { json!({ "ok": true, "hash": hash }) };
                        self.st.on_commit(run, &hash, reply)
                    }
                    LogCmd::Watch { root } => {
                        self.calls.push(json!(["watch", root]));
                        Vec::new()
                    }
                    LogCmd::Unwatch { root } => {
                        self.calls.push(json!(["unwatch", root]));
                        Vec::new()
                    }
                    LogCmd::Debounce { .. } => {
                        self.debounce = true;
                        Vec::new()
                    }
                    LogCmd::CancelDebounce => {
                        self.debounce = false;
                        Vec::new()
                    }
                };
                self.queue.extend(next);
            }
            if self.debounce {
                self.debounce = false;
                let cmds = self.st.debounce_fired(self.now, &zone);
                self.push(cmds);
                continue;
            }
            break;
        }
    }

    fn snap(&mut self, result: Value) -> Value {
        let st = &self.st;
        let detail = match &st.detail {
            None => Value::Null,
            Some(d) if d.get("ok").and_then(Value::as_bool) == Some(true) => d.get("hash").cloned().unwrap_or(Value::Null),
            Some(d) => json!(format!("!{}", d.get("error").and_then(Value::as_str).unwrap_or(""))),
        };
        json!({
            "result": result,
            "calls": std::mem::take(&mut self.calls),
            "root": st.root,
            "error": st.error,
            "pageError": st.page_error,
            "filters": st.filters,
            "commits": st.commits.iter().map(|c| c.hash.clone()).collect::<Vec<_>>(),
            "rows": st.rows,
            "mode": st.mode(),
            "more": st.more,
            "loading": st.loading,
            "loadingMore": st.loading_more,
            "selected": st.selected,
            "detail": detail,
            "detailLoading": st.detail_loading,
            "authors": st.authors(),
            "refsHead": st.refs.as_ref().and_then(|r| r.head.hash.clone()),
        })
    }
}

fn scenario(input: &Value) -> R {
    let g = |k: &str| input.get(k).cloned().unwrap_or(Value::Null);
    let cwd = g("cwd").as_str().unwrap_or("").to_string();
    let srv = Server {
        refs: g("refs"),
        total: g("total").as_u64().unwrap_or(0) as usize,
        size: g("size").as_u64().unwrap_or(5) as usize,
        detail_fail: serde_json::from_value(g("detailFail")).unwrap_or_default(),
        fail: 0,
        refs_fail: None,
        hold: false,
    };
    let (st, cmds) = LogState::new(&cwd, 0);
    let mut sim = Sim { st, srv, queue: cmds.into(), calls: Vec::new(), debounce: false, held: None, now: g("now").as_f64().unwrap_or(0.0) as i64, active: true, cwd };
    let zone = |_: i64| 0;
    let mut out = Vec::new();
    sim.pump();
    out.push(sim.snap(Value::Null));
    for step in g("steps").as_array().cloned().unwrap_or_default() {
        let sv = |k: &str| step.get(k).cloned().unwrap_or(Value::Null);
        let mut result = Value::Null;
        let mut reveal = false;
        let cmds = match sv("op").as_str().unwrap_or("") {
            "loadMore" => sim.st.load_more(sim.now, &zone),
            "setFilters" => sim.st.set_filters(&sv("patch").as_object().cloned().unwrap_or_else(Map::new)),
            "select" => sim.st.select(sv("hash").as_str().map(String::from)),
            "reveal" => {
                reveal = true;
                let max = sv("maxPages").as_u64().unwrap_or(10) as usize;
                sim.st.reveal(sv("hash").as_str().unwrap_or(""), max, sim.now, &zone)
            }
            "changed" => {
                let root = sv("root").as_str().unwrap_or("").to_string();
                let hit = sim.st.root.as_deref().is_some_and(|r| same_path(&root, r, false));
                if hit {
                    sim.st.changes_updated(&root, sim.active, false)
                } else {
                    Vec::new()
                }
            }
            "active" => {
                let on = sv("on").as_bool().unwrap_or(true);
                let was = sim.active;
                sim.active = on;
                if on && !was {
                    sim.st.refresh_if_moved()
                } else {
                    Vec::new()
                }
            }
            "cwd" => {
                let c = sv("cwd").as_str().unwrap_or("").to_string();
                if c != sim.cwd {
                    sim.cwd = c.clone();
                    sim.st.set_cwd(&c)
                } else {
                    Vec::new()
                }
            }
            "refsHead" => {
                if let Some(h) = sim.srv.refs.get_mut("head") {
                    h["hash"] = sv("hash");
                }
                Vec::new()
            }
            "refsFail" => {
                sim.srv.refs_fail = sv("error").as_str().map(String::from);
                Vec::new()
            }
            "failPages" => {
                sim.srv.fail = sv("n").as_u64().unwrap_or(0) as usize;
                Vec::new()
            }
            "hold" => {
                sim.srv.hold = true;
                Vec::new()
            }
            "release" => match sim.held.take() {
                Some((run, append, reply)) => sim.st.on_page(run, append, reply, sim.now, &zone),
                None => Vec::new(),
            },
            "refresh" => sim.st.refresh_if_moved(),
            "reload" => sim.st.reload(),
            "total" => {
                sim.srv.total = sv("n").as_u64().unwrap_or(0) as usize;
                Vec::new()
            }
            other => return Err(format!("unknown op {other}")),
        };
        sim.push(cmds);
        sim.pump();
        if reveal {
            result = json!(sim.st.revealed.unwrap_or(false));
        }
        out.push(sim.snap(result));
    }
    let cmds = sim.st.dispose();
    sim.push(cmds);
    sim.pump();
    out.push(json!({ "calls": std::mem::take(&mut sim.calls) }));
    Ok(Value::Array(out))
}

fn log_state_mod(f: &str, args: &[Value]) -> Option<R> {
    match f {
        "gitLogScenario" => Some(scenario(args.first().unwrap_or(&Value::Null))),
        _ => None,
    }
}

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    match module {
        "git_refs" => refs_mod(f, args),
        "log_query" => query_mod(f, args, env),
        "ref_prefs" => prefs_mod(f, args),
        "branch_name" => branch_mod(f, args),
        "log_state" => log_state_mod(f, args),
        _ => None,
    }
}
