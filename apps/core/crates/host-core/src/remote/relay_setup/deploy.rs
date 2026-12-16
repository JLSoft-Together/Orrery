use super::*;

impl Remote {
    pub(super) fn check_token(&self, token: &str) -> Res<Vec<Account>> {
        let http = self.http(API_BASE, token);
        cf_api::verify(http.as_ref())?;
        let accounts = cf_api::accounts(http.as_ref())?;
        if accounts.is_empty() {
            return Err("no_account");
        }
        if !self.secrets.write(TOKEN_SECRET, token) {
            return Err("keyring");
        }
        Ok(accounts)
    }

    pub fn relay_deploy(&self, arg: &Value, progress: &dyn Fn(&str)) -> Value {
        let saved = self.read_config().relay.account_id;
        let picked = match arg.as_str() {
            Some("") | None => saved.as_str(),
            Some(a) => a,
        };
        let Some(account) = Some(picked).filter(|a| cf_api::valid_account(a)) else { return json!({ "ok": false, "error": "no_account" }) };
        self.guarded(|| self.run_deploy(account, progress).map_err(Failure::from))
    }

    pub(super) fn guarded(&self, run: impl FnOnce() -> Result<String, Failure>) -> Value {
        let Some(guard) = self.acquire() else { return json!({ "ok": false, "error": "busy" }) };
        self.setup.cancel.store(false, Ordering::SeqCst);
        *lock(&self.setup.error) = None;
        *lock(&self.setup.warning) = None;
        self.host.changed(self.status());
        let out = match run() {
            Ok(url) => {
                let mut out = json!({ "ok": true, "url": url });
                if let Some(w) = *lock(&self.setup.warning) {
                    out["warning"] = Value::from(w);
                }
                out
            }
            Err(f) => {
                if f.code != "cancelled" && f.code != "pick_account" {
                    *lock(&self.setup.error) = Some(f.code);
                }
                let mut out = json!({ "ok": false, "error": f.code });
                if let (Some(o), Value::Object(extra)) = (out.as_object_mut(), f.extra) {
                    for (k, v) in extra {
                        o.entry(k).or_insert(v);
                    }
                }
                out
            }
        };
        drop(guard);
        self.host.changed(self.status());
        out
    }

    pub(super) fn run_deploy(&self, account_id: &str, progress: &dyn Fn(&str)) -> Res<String> {
        let token = self.saved_token().ok_or("no_token")?;
        let http = self.http(API_BASE, &token);
        let http = http.as_ref();
        progress("verify");
        cf_api::verify(http)?;
        self.cancelled()?;
        let account = cf_api::accounts(http)?.into_iter().find(|a| a.id == account_id).ok_or("no_account")?;
        self.cancelled()?;
        progress("subdomain");
        let sub = match cf_api::subdomain(http, account_id)? {
            Some(s) => s,
            None => cf_api::create_subdomain(http, account_id)?,
        };
        let url = cf_api::worker_url(&sub)?;
        self.cancelled()?;
        progress("upload");
        let meta = bundle_meta();
        if meta.is_null() {
            return Err("bundle");
        }
        let current = cf_api::migration_tag(http, account_id)?;
        self.cancelled()?;
        cf_api::upload(http, account_id, &Bundle { script: WORKER_JS, meta: &meta }, current.as_deref())?;
        self.cancelled()?;
        progress("enable");
        cf_api::enable_workers_dev(http, account_id)?;
        self.cancelled()?;
        self.finish_deploy(url, &account, "", progress)
    }

    pub(super) fn finish_deploy(&self, url: String, account: &Account, via: &str, progress: &dyn Fn(&str)) -> Res<String> {
        progress("health");
        let healthy = self.wait_health(&url)?;
        self.cancelled()?;
        *lock(&self.setup.warning) = (!healthy).then_some("health");
        let hash = bundle_hash();
        let changed = self.edit_config(|cfg| {
            let changed = cfg.relay.url != url;
            if changed {
                cfg.relay.url = url.clone();
                cfg.relay.registered = false;
            }
            cfg.relay.account_id = account.id.clone();
            cfg.relay.account_name = account.name.clone();
            cfg.relay.deployed_hash = hash;
            cfg.relay.via = via.to_owned();
            changed
        });
        if changed {
            self.restart_if_running();
        }
        progress("done");
        Ok(url)
    }

    pub(super) fn wait_health(&self, url: &str) -> Res<bool> {
        let (wait, gap) = {
            let env = lock(&self.setup.env);
            (env.health_wait, env.health_gap)
        };
        let http = self.http(url, "");
        let deadline = Instant::now() + wait;
        loop {
            self.cancelled()?;
            if http.call(Req::get("/health")).is_some_and(|r| r.status == 200 && r.body.trim() == "ok") {
                return Ok(true);
            }
            if Instant::now() >= deadline {
                return Ok(false);
            }
            std::thread::sleep(gap);
        }
    }

    pub(super) fn acquire_for_remove(&self) -> Option<BusyGuard<'_>> {
        if let Some(g) = self.acquire() {
            return Some(g);
        }
        if self.setup.removing.load(Ordering::SeqCst) {
            return None;
        }
        self.setup.cancel.store(true, Ordering::SeqCst);
        let deadline = Instant::now() + CANCEL_WAIT;
        while Instant::now() < deadline {
            std::thread::sleep(CANCEL_POLL);
            if let Some(g) = self.acquire() {
                return Some(g);
            }
        }
        None
    }

    pub fn relay_remove(&self, arg: &Value) -> Value {
        let delete_worker = arg.get("deleteWorker").and_then(Value::as_bool).unwrap_or(false);
        let Some(guard) = self.acquire_for_remove() else { return json!({ "ok": false, "error": "busy" }) };
        self.setup.removing.store(true, Ordering::SeqCst);
        let out = self.run_remove(delete_worker);
        self.setup.removing.store(false, Ordering::SeqCst);
        self.setup.cancel.store(false, Ordering::SeqCst);
        drop(guard);
        self.host.changed(self.status());
        out
    }

    pub(super) fn run_remove(&self, delete_worker: bool) -> Value {
        let cfg = self.read_config().relay;
        let mut worker_deleted = false;
        if delete_worker && !cfg.account_id.is_empty() {
            let confirmed = lock(&self.setup.confirm).as_ref().is_some_and(|f| f());
            if !confirmed {
                return json!({ "ok": false, "error": "cancelled" });
            }
            let deleted = match self.saved_token() {
                Some(token) => {
                    let http = self.http(API_BASE, &token);
                    cf_api::delete_script(http.as_ref(), &cfg.account_id)
                }
                None if cfg.via == VIA_WRANGLER => self.wrangler_delete(&cfg.account_id),
                None => Err("no_token"),
            };
            if let Err(e) = deleted {
                if e != "no_token" {
                    *lock(&self.setup.error) = Some(e);
                }
                return json!({ "ok": false, "error": e });
            }
            worker_deleted = true;
        }
        *lock(&self.setup.error) = None;
        *lock(&self.setup.warning) = None;
        let had_url = self.edit_config(|c| {
            let had = !c.relay.url.is_empty();
            c.relay.url.clear();
            c.relay.registered = false;
            c.relay.pending_revoke.clear();
            c.relay.account_id.clear();
            c.relay.account_name.clear();
            c.relay.deployed_hash.clear();
            c.relay.via.clear();
            had
        });
        if had_url {
            self.restart_if_running();
        }
        if !self.secrets.delete(TOKEN_SECRET) {
            return json!({ "ok": false, "error": "keyring", "workerDeleted": worker_deleted });
        }
        json!({ "ok": true, "workerDeleted": worker_deleted })
    }
}
