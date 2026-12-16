use super::*;

impl Remote {
    pub(super) fn wrangler(&self) -> Arc<dyn Wrangler> {
        lock(&self.setup.env).wrangler.clone().unwrap_or_else(|| Arc::new(Npx))
    }

    pub(super) fn wrangler_call(&self, w: &dyn Wrangler, args: &[&str], cwd: &Path, account: Option<&str>, timeout: Duration, cancel: &Arc<AtomicBool>) -> Result<Run, Failure> {
        let run = w.run(&Call { args, cwd, account, timeout }, cancel);
        if run.missing {
            return Err("no_node".into());
        }
        if run.cancelled || cancel.load(Ordering::SeqCst) {
            return Err("cancelled".into());
        }
        Ok(run)
    }

    pub fn relay_quick(&self, arg: &Value, progress: &dyn Fn(&str)) -> Value {
        let picked = arg.as_str().filter(|a| cf_api::valid_account(a)).map(str::to_owned);
        self.guarded(|| self.run_quick(picked, progress))
    }

    pub(super) fn whoami(&self, w: &dyn Wrangler, cwd: &Path) -> Result<Option<Vec<Account>>, Failure> {
        let cancel = self.setup.cancel.clone();
        let run = self.wrangler_call(w, &["whoami", "--json"], cwd, None, WHOAMI_WAIT, &cancel)?;
        if run.timed_out {
            return Err("timeout".into());
        }
        let text = run.text();
        match parse_whoami(&run.out) {
            Some(Who::In(list)) => Ok(Some(list)),
            Some(Who::Out) => Ok(None),
            None if !run.ok() && has_any(&text, &LOGGED_OUT) => Ok(None),
            None if has_any(&text, &OFFLINE) => Err("offline".into()),
            None => Err(fail("wrangler_failed", &run)),
        }
    }

    pub(super) fn run_quick(&self, picked: Option<String>, progress: &dyn Fn(&str)) -> Result<String, Failure> {
        let w = self.wrangler();
        let w = w.as_ref();
        let work = WorkDir::new()?;
        let cancel = self.setup.cancel.clone();
        progress("login");
        let mut who = self.whoami(w, &work.0)?;
        if who.is_none() {
            let run = self.wrangler_call(w, &["login"], &work.0, None, LOGIN_WAIT, &cancel)?;
            if run.timed_out {
                return Err("login_timeout".into());
            }
            if !run.ok() {
                return Err(if has_any(&run.text(), &OFFLINE) { "offline".into() } else { fail("login_cancelled", &run) });
            }
            self.cancelled()?;
            who = self.whoami(w, &work.0)?;
        }
        let accounts = who.ok_or("login_cancelled")?;
        let saved = self.read_config().relay;
        let wanted = picked.or_else(|| (saved.via == VIA_WRANGLER && !saved.account_id.is_empty()).then_some(saved.account_id));
        let account = match (wanted.and_then(|id| accounts.iter().find(|a| a.id == id)), accounts.as_slice()) {
            (Some(a), _) => a.clone(),
            (None, []) => return Err("no_account".into()),
            (None, [one]) => one.clone(),
            (None, many) => {
                return Err(Failure { code: "pick_account", extra: json!({ "accounts": many.iter().map(|a| json!({ "id": a.id, "name": a.name })).collect::<Vec<_>>() }) });
            }
        };
        self.cancelled()?;
        progress("deploy");
        let meta = bundle_meta();
        if meta.is_null() {
            return Err("bundle".into());
        }
        write_project(&work.0, &meta, WORKER_JS)?;
        let run = self.wrangler_call(w, &["deploy", "--no-bundle"], &work.0, Some(&account.id), DEPLOY_WAIT, &cancel)?;
        if run.timed_out {
            return Err("timeout".into());
        }
        let text = run.text();
        if !run.ok() {
            if text.contains(NO_SUBDOMAIN) {
                return Err(Failure { code: "subdomain_missing", extra: json!({ "link": onboarding(&account.id) }) });
            }
            if has_any(&text, &OFFLINE) {
                return Err("offline".into());
            }
            return Err(fail("deploy_failed", &run));
        }
        let url = deployed_url(&text).ok_or_else(|| fail("deploy_failed", &run))?;
        drop(work);
        self.cancelled()?;
        self.finish_deploy(url, &account, VIA_WRANGLER, progress).map_err(Failure::from)
    }

    pub(in crate::remote) fn wrangler_delete(&self, account: &str) -> Res<()> {
        let work = WorkDir::new()?;
        let w = self.wrangler();
        let cancel = Arc::new(AtomicBool::new(false));
        let run = self.wrangler_call(w.as_ref(), &["delete", "--name", SCRIPT, "--force"], &work.0, Some(account), DELETE_WAIT, &cancel).map_err(|f| f.code)?;
        if run.ok() || run.text().contains("does not exist") || run.text().contains("10007") {
            Ok(())
        } else if run.timed_out {
            Err("timeout")
        } else if has_any(&run.text(), &OFFLINE) {
            Err("offline")
        } else {
            Err("rejected")
        }
    }
}
