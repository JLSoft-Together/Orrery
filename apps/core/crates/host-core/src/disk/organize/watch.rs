use super::*;

impl Organize {
    pub fn start(&self) {
        self.load();
        self.sync_watchers();
    }

    pub fn sync_watchers(&self) {
        if self.disposed.load(Ordering::SeqCst) {
            return;
        }
        let s = self.load();
        let want: Vec<String> = if s.auto { s.sources.clone() } else { Vec::new() };
        let drop_keys: Vec<String> = lock(&self.slots).keys().filter(|k| !want.iter().any(|x| self.key(x) == **k)).cloned().collect();
        let dropped: Vec<Slot> = {
            let mut slots = lock(&self.slots);
            drop_keys.iter().filter_map(|k| slots.remove(k)).collect()
        };
        drop(dropped);
        if !drop_keys.is_empty() {
            let mut t = lock(&self.timers);
            t.due.retain(|(k, _), _| !drop_keys.contains(k));
        }
        for p in want {
            let fresh = !lock(&self.slots).contains_key(&self.key(&p));
            if fresh {
                self.open(&p);
            }
        }
    }

    pub(super) fn open(&self, source: &str) {
        let k = self.key(source);
        lock(&self.timers).due.remove(&(k.clone(), Act::Open));
        let me = self.me.clone();
        let src = source.to_owned();
        let made = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            let Some(o) = me.upgrade() else { return };
            match res {
                Ok(_) => o.schedule(&src, Act::Pass, o.cfg.stable_ms + 500),
                Err(_) => o.watch_failed(&src),
            }
        });
        let watcher = made.ok().and_then(|mut w| w.watch(Path::new(source), RecursiveMode::NonRecursive).is_ok().then_some(w));
        let ok = watcher.is_some();
        lock(&self.slots).insert(k, Slot { source: source.to_owned(), watcher });
        if ok {
            self.schedule(source, Act::Pass, 0);
        } else {
            self.watch_failed(source);
        }
    }

    pub(super) fn watch_failed(&self, source: &str) {
        let k = self.key(source);
        let old = {
            let mut slots = lock(&self.slots);
            match slots.get_mut(&k) {
                Some(slot) => slot.watcher.take(),
                None => return,
            }
        };
        drop(old);
        if !self.disposed.load(Ordering::SeqCst) {
            self.schedule(source, Act::Open, RETRY_MS.max(self.cfg.stable_ms));
        }
    }

    pub(super) fn schedule(&self, source: &str, act: Act, ms: u64) {
        if self.disposed.load(Ordering::SeqCst) || !lock(&self.slots).contains_key(&self.key(source)) {
            return;
        }
        let mut t = lock(&self.timers);
        t.due.insert((self.key(source), act), (source.to_owned(), Instant::now() + Duration::from_millis(ms)));
        if !t.running {
            t.running = true;
            let me = self.me.clone();
            std::thread::Builder::new().name("organize-timer".into()).spawn(move || timer_loop(me)).ok();
        }
        drop(t);
        self.wake.notify_all();
    }

    pub fn pass(&self, source: &str) -> usize {
        let _serial = lock(&self.serial);
        let s = self.load();
        if self.disposed.load(Ordering::SeqCst) || !s.auto || !s.sources.iter().any(|x| self.same(x, source)) {
            return 0;
        }
        let Ok(path) = self.check_source(source) else { return 0 };
        let k = self.key(source);
        let since = s.since.get(&k).copied().unwrap_or_else(|| self.now());
        let start = self.now();
        let locale = (self.cfg.locale)();
        let Ok(outcome) = build_plan(&path, &self.opts(&s, &locale, start, Some(since))) else { return 0 };
        let r = if outcome.moves.is_empty() { Executed { run: None, moved: 0, bytes: 0, failed: Vec::new(), retry_at: None } } else { self.execute(&path, &outcome.moves, &s.mode, true) };
        let mut next = start - self.cfg.stable_ms as f64;
        if let Some(p) = outcome.pending_min {
            next = next.min(p - 1.0);
        }
        for m in &outcome.moves {
            if r.failed.iter().any(|(n, reason)| *n == m.name && reason != "missing") {
                next = next.min(m.touched - 1.0);
            }
        }
        if next > since {
            let mut cur = self.load();
            cur.since.insert(k, next);
            self.store(cur);
        }
        let wakes: Vec<f64> = [outcome.wait_until, r.retry_at].into_iter().flatten().collect();
        if let Some(w) = wakes.into_iter().reduce(f64::min) {
            self.schedule(source, Act::Pass, (w - self.now() + 250.0).max(0.0) as u64);
        }
        r.moved
    }

    pub fn dispose(&self) {
        self.disposed.store(true, Ordering::SeqCst);
        let old: Vec<Slot> = lock(&self.slots).drain().map(|(_, s)| s).collect();
        drop(old);
        lock(&self.timers).due.clear();
        self.wake.notify_all();
    }
}
