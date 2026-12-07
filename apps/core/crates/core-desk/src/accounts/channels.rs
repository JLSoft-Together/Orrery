use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use core_bridge::homekey::home_key;
use serde_json::{json, Value};

use super::login::{Deps, Emit, Login, Timing, EVENT_CHANGED};
use super::pick::{self, Candidate, Limits};
use super::status::{env_for, status_of, Bins, Status};
use super::store::{Store, PICK_SYSTEM};
use super::{accounts_dir, default_root, remove, Provider};
use crate::{arg, Desk, DeskEnv, DeskError};

pub const MODULE: &str = "accounts";
const STATUS_TTL: Duration = Duration::from_secs(60);
const LOGOUT_TIMEOUT: Duration = Duration::from_secs(15);
const SHUTDOWN_WAIT: Duration = Duration::from_secs(6);
const SYSTEM: &str = PICK_SYSTEM;

type CacheMap = HashMap<(Provider, String), (Instant, Status)>;

pub struct StatusCache {
    store: Store,
    bins: Bins,
    timeout: Duration,
    map: Mutex<CacheMap>,
}

impl StatusCache {
    fn new(store: Store, bins: Bins, timeout: Duration) -> Self {
        StatusCache { store, bins, timeout, map: Mutex::new(HashMap::new()) }
    }

    pub fn get(&self, provider: Provider, id: &str) -> Option<Status> {
        let key = (provider, id.to_string());
        if let Some((at, s)) = self.map.lock().ok()?.get(&key) {
            if at.elapsed() < STATUS_TTL {
                return Some(s.clone());
            }
        }
        let home = if id == SYSTEM { None } else { Some(self.store.home_of(provider, id)?) };
        let s = status_of(&self.bins, provider, home.as_deref(), self.timeout).ok()?;
        self.map.lock().ok()?.insert(key, (Instant::now(), s.clone()));
        Some(s)
    }

    pub fn invalidate(&self, provider: Provider) {
        if let Ok(mut m) = self.map.lock() {
            m.retain(|(p, _), _| *p != provider);
        }
    }
}

#[derive(Clone)]
pub struct Service {
    store: Store,
    bins: Bins,
    cache: Arc<StatusCache>,
    login: Login,
    emit: Emit,
    timing: Timing,
}

fn provider_of(v: &Value) -> Option<Provider> {
    v.as_str().or_else(|| v.get("provider").and_then(Value::as_str)).and_then(Provider::parse)
}

fn id_of(v: &Value) -> Option<&str> {
    v.as_str().filter(|s| !s.is_empty())
}

fn fail(code: &str) -> Value {
    json!({"ok": false, "error": code})
}

fn ok() -> Value {
    json!({"ok": true})
}

pub fn expires_ms(raw: Option<&str>) -> Option<Value> {
    let t = raw?.trim();
    if let Ok(n) = t.parse::<u64>() {
        return Some(json!(n));
    }
    t.parse::<f64>().ok().filter(|f| f.is_finite() && *f >= 0.0).map(|f| json!(f))
}

fn clean(s: Option<String>) -> Value {
    s.filter(|v| !v.is_empty()).map_or(Value::Null, Value::String)
}

impl Service {
    pub fn new(store: Store, bins: Bins, emit: Emit, timing: Timing, backfill: bool, shared_root: Arc<dyn Fn(Provider) -> PathBuf + Send + Sync>) -> Self {
        let cache = Arc::new(StatusCache::new(store.clone(), bins.clone(), timing.status_timeout));
        let c1 = cache.clone();
        let c2 = cache.clone();
        let deps = Deps {
            store: store.clone(),
            bins: bins.clone(),
            emit: emit.clone(),
            timing,
            backfill,
            shared_root,
            system_email: Arc::new(move |p| c1.get(p, SYSTEM).and_then(|s| s.email)),
            invalidate: Arc::new(move |p| c2.invalidate(p)),
        };
        Service { store, bins, cache, login: Login::new(deps), emit, timing }
    }

    fn home_key_of(&self, provider: Provider, id: &str) -> String {
        match self.store.home_of(provider, id).filter(|_| id != SYSTEM) {
            Some(h) => home_key(&h),
            None => home_key(&default_root(provider)),
        }
    }

    fn statuses(&self, provider: Provider, ids: &[String]) -> Vec<Option<Status>> {
        std::thread::scope(|s| {
            let jobs: Vec<_> = ids.iter().map(|id| s.spawn(move || self.cache.get(provider, id))).collect();
            jobs.into_iter().map(|j| j.join().ok().flatten()).collect()
        })
    }

    fn group_json(&self, provider: Provider) -> Value {
        let g = self.store.load().accounts.group(provider).clone();
        let mut ids = vec![SYSTEM.to_string()];
        ids.extend(g.list.iter().map(|e| e.id.clone()));
        let st = self.statuses(provider, &ids);
        let mut list = Vec::new();
        for (i, id) in ids.iter().enumerate() {
            let status = st[i].clone();
            let entry = g.list.iter().find(|e| &e.id == id);
            let logged_in = status.as_ref().is_some_and(|s| s.logged_in);
            let email = status.as_ref().and_then(|s| s.email.clone()).or_else(|| entry.map(|e| e.email.clone()));
            let plan = status.as_ref().and_then(|s| s.plan.clone()).or_else(|| entry.and_then(|e| e.plan.clone()));
            let mut row = json!({"id": id, "email": clean(email), "plan": clean(plan), "loggedIn": logged_in, "homeKey": self.home_key_of(provider, id)});
            if let (Some(ms), Some(o)) = (status.as_ref().and_then(|s| expires_ms(s.expires_at.as_deref())), row.as_object_mut()) {
                o.insert("loginExpiresAt".into(), ms);
            }
            list.push(row);
        }
        json!({"pick": g.pick, "list": list})
    }

    pub fn list(&self) -> Value {
        json!({"claude": self.group_json(Provider::Claude), "codex": self.group_json(Provider::Codex)})
    }

    pub fn add(&self, provider: Provider) -> Value {
        match self.login.start(provider, None) {
            Ok(id) => json!({"id": id}),
            Err(_) => Value::Null,
        }
    }

    pub fn relogin(&self, provider: Provider, id: &str) -> Value {
        if id == SYSTEM {
            return fail("system");
        }
        match self.login.start(provider, Some(id)) {
            Ok(_) => ok(),
            Err(e) => fail(e.code()),
        }
    }

    pub fn shutdown(&self) -> bool {
        self.login.shutdown(SHUTDOWN_WAIT)
    }

    pub fn cancel(&self, provider: Provider, id: &str) -> Value {
        self.login.cancel(provider, id);
        ok()
    }

    pub fn pick(&self, provider: Provider, pick: &str) -> Value {
        let auto = pick == super::store::PICK_AUTO;
        let candidates = if auto { self.candidates(provider) } else { Vec::new() };
        match pick::set_pick(&self.store, provider, pick, &candidates, &Limits::new(), crate::util::now_ms()) {
            Ok(()) => {
                if auto {
                    (self.emit)(EVENT_CHANGED, json!({}));
                }
                ok()
            }
            Err(pick::PickError::Unknown) => fail("unknown"),
            Err(pick::PickError::Io) => fail("io"),
        }
    }

    fn candidates(&self, provider: Provider) -> Vec<Candidate> {
        let g = self.store.load().accounts.group(provider).clone();
        let mut ids = vec![SYSTEM.to_string()];
        ids.extend(g.list.iter().map(|e| e.id.clone()));
        let st = self.statuses(provider, &ids);
        ids.into_iter().zip(st).map(|(id, s)| Candidate { id, logged_in: s.is_some_and(|s| s.logged_in) }).collect()
    }

    pub fn remove(&self, provider: Provider, id: &str, in_use: &[String]) -> Value {
        if id == SYSTEM {
            return fail("system");
        }
        if in_use.iter().any(|u| u == id) || self.login.active(provider).as_deref() == Some(id) {
            return fail("busy");
        }
        if !self.store.load().accounts.group(provider).has(id) {
            return fail("unknown");
        }
        let Some(home) = self.store.home_of(provider, id) else { return fail("unknown") };
        self.logout(provider, &home);
        let Some(dir) = home.parent() else { return fail("io") };
        remove::remove_account(dir);
        if home.exists() {
            return fail("failed");
        }
        if self.store.remove_entry(provider, id).is_err() {
            return fail("io");
        }
        self.cache.invalidate(provider);
        (self.emit)(EVENT_CHANGED, json!({}));
        ok()
    }

    fn logout(&self, provider: Provider, home: &Path) {
        let args: &[&str] = match provider {
            Provider::Claude => &["auth", "logout"],
            Provider::Codex => &["logout"],
        };
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let env = env_for(provider, Some(home));
        let opts = crate::claude::proc::RunOpts { file: self.bins.program(provider), args: &args, cwd: ".", env: &env, stdin: None, timeout: LOGOUT_TIMEOUT.min(self.timing.status_timeout * 3), tree: true, cap: 4096 };
        let _ = crate::claude::proc::run(opts);
    }
}

pub fn register(desk: &mut Desk, env: &DeskEnv) {
    let emitter = desk.emitter();
    let emit: Emit = Arc::new(move |event, payload| emitter.emit(event, payload));
    let svc = Service::new(Store::new(accounts_dir(&env.data_dir)), Bins::system(), emit, Timing::default(), true, Arc::new(default_root));
    let s = svc.clone();
    desk.on_close(Arc::new(move || {
        s.shutdown();
    }));
    let s = svc.clone();
    desk.on(MODULE, "ccm:accounts-list", move |_ctx, _args| Ok(s.list()));
    let s = svc.clone();
    desk.on(MODULE, "ccm:accounts-add", move |_ctx, args| Ok(provider_of(arg(args, 0)).map_or(Value::Null, |p| s.add(p))));
    let s = svc.clone();
    desk.on(MODULE, "ccm:accounts-relogin", move |_ctx, args| both(args, |p, id| s.relogin(p, id)));
    let s = svc.clone();
    desk.on(MODULE, "ccm:accounts-cancel", move |_ctx, args| both(args, |p, id| s.cancel(p, id)));
    let s = svc.clone();
    desk.on(MODULE, "ccm:accounts-pick", move |_ctx, args| both(args, |p, pick| s.pick(p, pick)));
    let s = svc;
    desk.on(MODULE, "ccm:accounts-remove", move |_ctx, args| {
        let in_use: Vec<String> = arg(args, 2).as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
        both(args, |p, id| s.remove(p, id, &in_use))
    });
}

fn both(args: &[Value], f: impl FnOnce(Provider, &str) -> Value) -> Result<Value, DeskError> {
    match (provider_of(arg(args, 0)), id_of(arg(args, 1))) {
        (Some(p), Some(id)) => Ok(f(p, id)),
        _ => Ok(fail("args")),
    }
}

#[cfg(test)]
mod tests;
