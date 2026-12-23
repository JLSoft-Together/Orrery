use super::*;

pub(super) fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map_or_else(std::env::temp_dir, PathBuf::from)
}

pub(super) type Prepare<'a> = &'a dyn Fn(Provider, &str) -> std::io::Result<Option<PathBuf>>;

pub(super) fn accounts_for(mcp: Option<&McpLink>, data: Option<&Path>) -> PathBuf {
    mcp.and_then(|m| m.config.as_deref()).and_then(Path::parent).or(data).map_or_else(|| accounts_dir(&data_dir_from_env()), accounts_dir)
}

pub fn resolve(rid: &str, msg: &Value, live: usize, home: &Path, mcp: Option<&McpLink>) -> (Value, Option<String>) {
    let dir = accounts_for(mcp, None);
    resolve_with(rid, msg, live, home, mcp, &dir, &|p, id| prepare_for_spawn(&dir, p, id))
}

pub fn resolve_with(rid: &str, msg: &Value, live: usize, home: &Path, mcp: Option<&McpLink>, accounts: &Path, prepare: Prepare) -> (Value, Option<String>) {
    let fail = |m: &str| (json!({ "t": "resolved", "rid": rid, "ok": false, "message": m }), None);
    let preset = msg.get("preset").and_then(Value::as_str).unwrap_or("");
    if !PRESETS.contains(&preset) {
        return fail("preset");
    }
    let Some(cwd) = resolve_cwd(msg.get("cwd").and_then(Value::as_str), home) else { return fail("cwd") };
    if live >= MAX_LIVE {
        return fail("limit");
    }
    let resume = msg.get("resume").and_then(Value::as_str);
    if msg.get("resume").is_some() && (preset == "shell" || !resume.is_some_and(is_session_id)) {
        return fail("preset");
    }
    let fork = msg.get("fork").and_then(Value::as_bool) == Some(true);
    if fork && (resume.is_none() || !matches!(preset, "claude" | "codex")) {
        return fail("preset");
    }
    let wanted = msg.get("account").and_then(Value::as_str).filter(|a| !a.is_empty() && *a != "system");
    let provider = Provider::parse(preset).filter(|_| wanted.is_some());
    let mut account_home: Option<PathBuf> = None;
    let mut account_missing = false;
    if let (Some(provider), Some(id)) = (provider, wanted) {
        match prepare(provider, id) {
            Ok(Some(h)) => account_home = Some(h),
            Ok(None) => account_missing = true,
            Err(_) => return fail("account"),
        }
    }
    let minted = (preset == "claude" && (resume.is_none() || fork) && msg.get("open").is_none()).then(|| msg.get("session").and_then(Value::as_str)).flatten().filter(|s| is_session_id(s));
    let open = msg.get("open").and_then(Value::as_str);
    let ticket = open.and_then(|o| mcp.and_then(|m| m.reg.take_ticket(o, preset)));
    let (ticket_session, ticket_name) = ticket.clone().unwrap_or((None, None));
    let session = ticket_session.as_deref().or(minted);
    let config = mcp.and_then(|m| m.config.as_deref()).filter(|f| f.is_file() || crate::mcp::write_config(f));
    let want_shim = msg.get("shim").and_then(Value::as_bool) == Some(true);
    let shim_dir = config.filter(|_| want_shim).and_then(shim_dir_for).filter(|d| write_shims(d, cfg!(windows)));
    let nonce = (preset == "shell" && msg.get("integrate").and_then(Value::as_bool) == Some(true)).then(|| random_hex(16));
    let zsh_init = config.filter(|_| (shim_dir.is_some() || nonce.is_some()) && !cfg!(windows)).and_then(init_dir_for).filter(|d| write_zsh_init(d) && (nonce.is_none() || write_bash_init(d)));
    let launch = msg.get("launch");
    let launch_str = |k: &str| launch.and_then(|l| l.get(k)).and_then(Value::as_str).map(str::to_owned);
    let opts = AgentOpts {
        mcp: config.is_some(),
        name: ticket_name.or_else(|| msg.get("name").and_then(Value::as_str).map(str::to_owned)),
        shim: shim_dir.is_some(),
        zsh_init: zsh_init.map(|d| d.to_string_lossy().into_owned()),
        nonce: nonce.clone(),
        model: launch_str("model"),
        permission: launch_str("permission"),
        effort: launch_str("effort"),
        fork,
    };
    let get = |k: &str| std::env::var(k).ok();
    let spec = preset_command_with(preset, cfg!(windows), &get, resume, session, &opts);
    let mut env: serde_json::Map<String, Value> = serde_json::Map::new();
    let base_env = match &account_home {
        Some(h) => account_env::with_account_home(preset, child_env(std::env::vars()), h),
        None => child_env(std::env::vars()),
    };
    for (k, v) in base_env.into_iter().chain(spec.env) {
        env.insert(k, Value::String(v));
    }
    if let Some(dir) = &shim_dir {
        apply_pane_shim_env(&mut env, preset, cfg!(windows), &dir.to_string_lossy());
        apply_accounts_env(&mut env, &accounts.to_string_lossy());
    }
    let id = msg.get("pane").and_then(Value::as_str).filter(|p| is_session_id(p)).map_or_else(uuid, str::to_owned);
    let agent = if fork { session } else { resume.or(session) };
    if let Some(m) = mcp {
        let cwd_text = cwd.to_string_lossy().into_owned();
        let token = m.reg.add(&id, preset, &cwd_text, agent, open.filter(|_| ticket.is_some()));
        env.insert("ORRERY_API".into(), json!(format!("http://127.0.0.1:{}", m.port)));
        env.insert("ORRERY_TOKEN".into(), json!(token));
        if let Some(file) = config {
            env.insert("ORRERY_MCP_CONFIG".into(), json!(file.to_string_lossy()));
        }
        apply_loopback_no_proxy(&mut env, cfg!(windows));
    }
    let mut reply = json!({ "t": "resolved", "rid": rid, "ok": true, "id": id, "file": spec.file, "args": spec.args, "env": env, "cwd": cwd.to_string_lossy() });
    if let Some(agent) = agent {
        reply["agentSession"] = json!(agent);
    }
    if account_missing {
        reply["accountMissing"] = json!(true);
    }
    if let Some(n) = nonce.filter(|_| spec.integrated) {
        reply["si"] = json!(n);
    }
    (reply, Some(id))
}

pub fn live_roots(dirs: &[PaneDir]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for d in dirs.iter().filter(|d| !d.exited) {
        for dir in std::iter::once(&d.cwd).chain(d.live_cwd.as_ref()) {
            if !dir.is_empty() && !out.contains(dir) {
                out.push(dir.clone());
            }
        }
    }
    out
}

pub(super) fn answer(msg: &Value, panes: &mut Panes, home: &Path, mcp: Option<&McpLink>) -> Option<Value> {
    let pane_id = msg.get("id").and_then(Value::as_str);
    let t = msg.get("t").and_then(Value::as_str)?;
    let rid = msg.get("rid").and_then(Value::as_str).unwrap_or("");
    match t {
        "resolve" => {
            let live = panes.live.values().filter(|alive| **alive).count();
            let dir = accounts_for(mcp, panes.data.as_deref());
            let mut inner = msg.get("msg").cloned().unwrap_or(Value::Null);
            let taken = inner.get("pane").and_then(Value::as_str).is_some_and(|p| panes.dirs.contains_key(p));
            if let Some(o) = inner.as_object_mut().filter(|_| taken) {
                o.remove("pane");
            }
            let (reply, id) = resolve_with(rid, &inner, live, home, mcp, &dir, &|p, id| prepare_for_spawn(&dir, p, id));
            if let Some(id) = id {
                let cwd = reply.get("cwd").and_then(Value::as_str).unwrap_or("").to_owned();
                panes.dirs.insert(id.clone(), PaneDir { cwd, live_cwd: None, exited: false });
                panes.live.insert(id, true);
            }
            Some(reply)
        }
        "spawned" | "pid" => {
            let pid = msg.get("pid").and_then(Value::as_u64).and_then(|p| u32::try_from(p).ok()).unwrap_or(0);
            if let (Some(id), Some(m)) = (pane_id, mcp) {
                if t == "spawned" {
                    m.reg.spawned(id, pid);
                } else {
                    m.reg.set_pid(id, pid);
                }
            }
            None
        }
        "exited" => {
            if let Some(id) = pane_id {
                panes.live.insert(id.to_owned(), false);
                if let Some(d) = panes.dirs.get_mut(id) {
                    d.exited = true;
                }
                if let Some(m) = mcp {
                    m.reg.exited(id);
                }
            }
            None
        }
        "removed" => {
            if let Some(id) = pane_id {
                panes.live.remove(id);
                panes.dirs.remove(id);
                if let Some(m) = mcp {
                    m.reg.removed(id);
                }
            }
            None
        }
        "cwd" => {
            let raw = msg.get("cwd").and_then(Value::as_str).unwrap_or("");
            let ok = (!raw.is_empty()).then(|| resolve_cwd(Some(raw), home)).flatten().filter(|p| p.parent().is_some());
            if let (Some(id), Some(p)) = (pane_id, ok.as_ref()) {
                if let Some(d) = panes.dirs.get_mut(id) {
                    d.live_cwd = Some(p.to_string_lossy().into_owned());
                }
                if let Some(m) = mcp {
                    m.reg.set_live_cwd(id, &p.to_string_lossy());
                }
            }
            Some(json!({ "t": "cwd-ok", "rid": rid, "cwd": ok.map(|p| p.to_string_lossy().into_owned()) }))
        }
        _ => None,
    }
}

pub(super) fn branch_target(msg: &Value, reply: Option<&Value>, panes: &Panes) -> Option<(String, String)> {
    let id = msg.get("id").and_then(Value::as_str)?;
    let dir = match msg.get("t").and_then(Value::as_str)? {
        "spawned" => panes.dirs.get(id).filter(|d| !d.exited).map(|d| d.cwd.clone())?,
        "cwd" => reply?.get("cwd").and_then(Value::as_str)?.to_owned(),
        _ => return None,
    };
    (!dir.is_empty()).then(|| (id.to_owned(), dir))
}
