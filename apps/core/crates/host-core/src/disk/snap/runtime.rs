use super::*;

impl DiskSnap {
    pub fn new(disk_dir: &Path) -> Self {
        let file = disk_dir.join("schedule.json");
        DiskSnap {
            store: Store::new(disk_dir.join("snapshots")),
            sched: Mutex::new(Sched { data: read_schedule(&file), running: false, started_at: 0, paused_by_us: false }),
            file,
            serial: Mutex::new(()),
            ticking: AtomicBool::new(false),
            stopped: AtomicBool::new(false),
            cache: Mutex::new(None),
            alert_at: Mutex::new(None),
        }
    }

    pub fn list(&self) -> Vec<Value> {
        self.store.list()
    }

    pub(super) fn capture(&self, m: &DiskMap) -> Option<Snapshot> {
        let st = m.status().ok()?;
        let roots = m.scheduled_roots(&status_roots(&st));
        if st["indexed"] != json!(true) || roots.is_empty() {
            return None;
        }
        let summary = m.host.call("disk.summary", json!({ "roots": roots, "depth": DEPTH })).unwrap_or(Value::Null);
        let mut volumes = m.volumes();
        if let Some(free) = fake()["free"].as_f64() {
            for v in volumes.as_array_mut().into_iter().flatten() {
                v["free"] = json!(free);
            }
        }
        let vols: Vec<Value> = volumes.as_array().into_iter().flatten().filter(|v| v["network"] != json!(true)).map(|v| json!({ "mount": v["mount"], "label": v["label"], "free": v["free"], "total": v["total"] })).collect();
        to_snapshot(&summary, &Value::Array(vols), now_ms())
    }

    pub fn on_done(&self, core: &HostCore, m: &DiskMap, done: &Value) {
        let bg = self.note_done(core, done);
        *lock(&self.cache) = None;
        if done["ok"] != json!(true) {
            return;
        }
        let _g = lock(&self.serial);
        let prev = if bg { self.store.latest() } else { None };
        let Some(cur) = self.capture(m) else { return };
        if let Some(meta) = self.store.write(&cur) {
            core.emit(SNAP_EVENT, meta);
        }
        if let Some(prev) = prev {
            self.report(core, &prev, &cur, false);
        }
    }

    pub fn on_alert(&self, core: &HostCore, m: &DiskMap) -> bool {
        let _g = lock(&self.serial);
        let Some(base) = self.store.latest() else { return false };
        let Some(cur) = self.capture(m) else { return false };
        self.report(core, &base, &cur, true)
    }

    pub(super) fn report(&self, core: &HostCore, base: &Snapshot, cur: &Snapshot, alert: bool) -> bool {
        if !lock(&self.sched).data.telegram {
            return false;
        }
        let now = now_ms();
        if alert && lock(&self.alert_at).is_some_and(|at| now >= at && now - at < report::ALERT_GAP_MS) {
            return false;
        }
        let en = core.locale().starts_with("en");
        let home = crate::disk::map::home_of(core);
        let Some(body) = report::compose_local(base, cur, alert, en, Plat::host(), &home) else { return false };
        if !report::telegram_on(core) {
            return false;
        }
        let ok = report::send(core, &body);
        if ok && alert {
            *lock(&self.alert_at) = Some(now);
        }
        ok
    }

    pub fn compare(&self, m: &DiskMap, raw: &Value) -> Value {
        let Some(id) = raw["id"].as_str().filter(|i| is_snapshot_id(i)).map(str::to_owned) else { return Value::Null };
        let path = match &raw["path"] {
            Value::Null => String::new(),
            Value::String(s) if s.chars().count() <= PATH_MAX && !s.contains('\0') => s.clone(),
            _ => return Value::Null,
        };
        let now = now_ms();
        let plat = Plat::host();
        let mut cache = lock(&self.cache);
        let fresh = cache.as_ref().is_some_and(|(cid, at, _, _)| *cid == id && now.saturating_sub(*at) <= COMPARE_TTL_MS);
        if path.is_empty() || !fresh {
            let Some(snap) = self.store.read(&id) else { return Value::Null };
            let Some(base) = self.store.list().into_iter().find(|meta| meta["id"] == json!(id)) else { return Value::Null };
            let Some(cur) = self.capture(m) else { return Value::Null };
            *cache = Some((id.clone(), now, base, build_compared(&snap, &cur, plat)));
        }
        let Some((_, _, base, compared)) = cache.as_ref() else { return Value::Null };
        compare_at(compared, &path, plat, base)
    }

    pub(super) fn state_of(s: &Sched) -> Value {
        let last = match (s.data.last_at, s.data.fail_at) {
            (last, Some(fail)) if last.is_none_or(|l| fail > l) => json!({ "at": fail, "ok": false }),
            (Some(l), _) => json!({ "at": l, "ok": true }),
            _ => Value::Null,
        };
        json!({ "freq": s.data.freq, "telegram": s.data.telegram, "last": last, "running": s.running, "paused": s.running && s.paused_by_us })
    }

    pub fn schedule_state(&self) -> Value {
        Self::state_of(&lock(&self.sched))
    }

    pub(super) fn save(&self, data: &ScheduleFile) {
        let mut o = json!({ "freq": data.freq, "telegram": data.telegram });
        for (k, v) in [("lastAt", data.last_at), ("failAt", data.fail_at), ("attemptAt", data.attempt_at)] {
            if let Some(v) = v {
                o[k] = json!(v);
            }
        }
        if let Some(dir) = self.file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = self.file.with_extension("json.tmp");
        if std::fs::write(&tmp, o.to_string()).and_then(|_| std::fs::rename(&tmp, &self.file)).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }

    pub(super) fn emit(&self, core: &HostCore) {
        core.emit(SCHEDULE_EVENT, self.schedule_state());
    }

    pub fn schedule_set(&self, core: &HostCore, m: &DiskMap, raw: &Value) -> Value {
        let cancel = {
            let mut s = lock(&self.sched);
            if let Some(f) = raw["freq"].as_str().filter(|f| is_freq(f)) {
                s.data.freq = f.to_owned();
            }
            if let Some(t) = raw["telegram"].as_bool() {
                s.data.telegram = t;
            }
            self.save(&s.data);
            s.data.freq == "off" && s.running
        };
        if cancel {
            m.control("cancel");
        }
        self.emit(core);
        self.schedule_state()
    }

    pub(super) fn note_done(&self, core: &HostCore, done: &Value) -> bool {
        {
            let mut s = lock(&self.sched);
            if !s.running {
                return false;
            }
            s.running = false;
            s.paused_by_us = false;
            if done["ok"] == json!(true) {
                s.data.last_at = Some(now_ms());
            } else if done["cancelled"] != json!(true) {
                s.data.fail_at = Some(now_ms());
            }
            self.save(&s.data);
        }
        self.emit(core);
        true
    }

    pub fn before_scan(&self, m: &DiskMap) {
        if !lock(&self.sched).running {
            return;
        }
        m.control("cancel");
        let end = std::time::Instant::now() + PREEMPT;
        while lock(&self.sched).running && std::time::Instant::now() < end {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    pub(super) fn tick(&self, core: &HostCore, m: &DiskMap) {
        if self.ticking.swap(true, Ordering::SeqCst) {
            return;
        }
        self.tick_inner(core, m);
        self.ticking.store(false, Ordering::SeqCst);
    }

    pub(super) fn tick_inner(&self, core: &HostCore, m: &DiskMap) {
        let now = now_ms();
        let (running, started_at, paused) = {
            let s = lock(&self.sched);
            (s.running, s.started_at, s.paused_by_us)
        };
        if running {
            let st = m.host.call("disk.status", json!({})).ok().map(|v| to_status(&v));
            if st.as_ref().is_some_and(|st| st["scanning"] != json!(true)) && now.saturating_sub(started_at) > 10_000 {
                {
                    let mut s = lock(&self.sched);
                    s.running = false;
                    s.paused_by_us = false;
                }
                self.emit(core);
                return;
            }
            let idle = idle_seconds();
            let busy = idle < IDLE_PAUSE_S || on_battery();
            if !paused && busy && m.control("pause") {
                lock(&self.sched).paused_by_us = true;
                self.emit(core);
            } else if paused && !busy && idle >= IDLE_RESUME_S && m.control("resume") {
                lock(&self.sched).paused_by_us = false;
                self.emit(core);
            }
            return;
        }
        if !due(&lock(&self.sched).data, now) {
            return;
        }
        if idle_seconds() < IDLE_START_S || on_battery() {
            return;
        }
        let Ok(st) = m.status() else { return };
        let roots = m.scheduled_roots(&status_roots(&st));
        if st["indexed"] != json!(true) || st["scanning"] == json!(true) || roots.is_empty() {
            return;
        }
        {
            let mut s = lock(&self.sched);
            s.data.attempt_at = Some(now);
            self.save(&s.data);
            s.running = true;
            s.started_at = now;
            s.paused_by_us = false;
        }
        let started = m.host.call("disk.scan", json!({ "roots": roots, "level": "light", "excludes": [], "save": true })).is_ok();
        if started {
            m.host.mark_scanning(true);
        } else {
            lock(&self.sched).running = false;
        }
        self.emit(core);
    }

    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
    }
}

pub fn start(core: &HostCore, map: Weak<DiskMap>) {
    let weak = core.weak();
    let every = Duration::from_millis(tick_ms());
    let _ = std::thread::Builder::new().name("disk-schedule".into()).spawn(move || loop {
        std::thread::sleep(every);
        let Some(m) = map.upgrade() else { return };
        if m.snap.stopped.load(Ordering::SeqCst) {
            return;
        }
        let Some(core) = weak.upgrade() else { return };
        m.snap.tick(&core, &m);
    });
}
