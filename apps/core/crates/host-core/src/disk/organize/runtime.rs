use super::*;

pub(super) fn timer_loop(me: Weak<Organize>) {
    loop {
        let Some(o) = me.upgrade() else { return };
        let mut t = lock(&o.timers);
        if o.disposed.load(Ordering::SeqCst) {
            t.running = false;
            return;
        }
        let now = Instant::now();
        let next = t.due.iter().min_by_key(|(_, (_, at))| *at).map(|(k, (src, at))| (k.clone(), src.clone(), *at));
        match next {
            None => {
                let (g, _) = o.wake.wait_timeout(t, Duration::from_secs(60)).unwrap_or_else(|e| e.into_inner());
                if g.due.is_empty() {
                    let mut g = g;
                    g.running = false;
                    return;
                }
            }
            Some((k, src, at)) if at <= now => {
                t.due.remove(&k);
                drop(t);
                match k.1 {
                    Act::Pass => {
                        o.pass(&src);
                    }
                    Act::Open => {
                        if lock(&o.slots).contains_key(&k.0) {
                            o.open(&src);
                        }
                    }
                }
            }
            Some((_, _, at)) => {
                let _ = o.wake.wait_timeout(t, at - now);
            }
        }
    }
}

pub(super) fn e2e_on() -> bool {
    cfg!(debug_assertions) || crate::config::e2e_isolated()
}

pub(super) fn e2e_var(name: &str) -> Option<String> {
    if !e2e_on() {
        return None;
    }
    std::env::var(format!("CCM_E2E_ORGANIZE_{name}")).ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

pub(super) fn build(core: &HostCore) -> Arc<Organize> {
    let dir_of = |d: UserDir| core.ui().user_dir(d).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let stable = e2e_var("STABLE_MS").and_then(|v| v.parse::<u64>().ok()).unwrap_or(rules::STABLE_MS);
    let (la, ba) = (core.weak(), core.weak());
    let cfg = Config {
        data_dir: core.data_dir.clone(),
        plat: Plat::host(),
        home: crate::disk::map::home_of(core),
        downloads: e2e_var("DOWNLOADS").unwrap_or_else(|| dir_of(UserDir::Download)),
        desktop: e2e_var("DESKTOP").unwrap_or_else(|| dir_of(UserDir::Desktop)),
        app_dirs: crate::disk::map::app_dirs(core),
        stable_ms: stable,
        locale: Box::new(move || la.upgrade().map(|c| c.locale()).unwrap_or_default()),
        broadcast: Box::new(move |payload| {
            if let Some(c) = ba.upgrade() {
                c.emit(CHANGED, payload);
            }
        }),
    };
    Organize::new(cfg)
}

pub(super) fn service(core: &HostCore) -> Arc<Organize> {
    core.disk.organize.get_or_init(|| build(core)).clone()
}

pub fn start(core: &HostCore) {
    let weak = core.weak();
    std::thread::spawn(move || {
        if let Some(c) = weak.upgrade() {
            service(&c).start();
        }
    });
}

pub fn stop(core: &HostCore) {
    if let Some(s) = core.disk.organize.get() {
        s.dispose();
    }
}

pub(super) fn pick(core: &HostCore) -> Option<String> {
    if let Some(p) = e2e_var("PICK") {
        return Some(p);
    }
    crate::disk::moves::pick_folder(core)
}

pub(super) fn no_state(stable: u64) -> Value {
    json!({ "settings": { "sources": [], "source": "", "mode": "type", "kinds": [], "rules": [], "auto": false }, "sources": [], "runs": [], "watching": [], "stableMs": stable })
}

pub fn dispatch(core: &HostCore, channel: &str, args: &[Value]) -> Result<Value, String> {
    if !handles(channel) {
        return Err(format!("not ported: {channel}"));
    }
    let o = service(core);
    let a = args.first().cloned().unwrap_or(Value::Null);
    let stable = o.cfg.stable_ms;
    let core2 = core;
    let o2 = o.clone();
    let ch = channel.to_owned();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || match ch.as_str() {
        "ccm:organize-state" => o2.state(),
        "ccm:organize-settings" => o2.patch(&a),
        "ccm:organize-add-source" => {
            let p = match a.as_str() {
                Some("downloads") => Some(o2.cfg.downloads.clone()),
                Some("desktop") => Some(o2.cfg.desktop.clone()),
                Some("pick") => pick(core2),
                _ => None,
            };
            o2.add_source(p)
        }
        "ccm:organize-remove-source" => o2.remove_source(&a),
        "ccm:organize-plan" => o2.plan(&a),
        "ccm:organize-run" => o2.run(&a),
        "ccm:organize-undo" => o2.undo(&a),
        _ => crate::disk::organize_junk::scan(core2, &o2.cfg.app_dirs),
    }));
    Ok(r.unwrap_or_else(|_| match channel {
        "ccm:organize-add-source" => json!({ "state": no_state(stable), "reason": "failed" }),
        "ccm:organize-plan" => json!({ "id": "", "source": "", "mode": "type", "items": [], "skipped": [], "error": "failed" }),
        "ccm:organize-run" => json!({ "run": null, "moved": 0, "bytes": 0, "failed": [], "error": "failed" }),
        "ccm:organize-undo" => json!({ "restored": 0, "conflicts": [], "dirs": 0, "error": "failed" }),
        "ccm:organize-junk" => json!({ "indexed": false, "items": [] }),
        _ => no_state(stable),
    }))
}
