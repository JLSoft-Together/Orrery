use super::*;

pub fn base_name(name: &str) -> String {
    let n = name.trim().to_lowercase();
    n.strip_suffix(".exe").map(str::to_owned).unwrap_or(n)
}

pub fn tag_of(name: &str) -> Option<&'static str> {
    let b = base_name(name);
    if AGENT.contains(&b.as_str()) {
        return Some("agent");
    }
    if DEV.contains(&b.as_str()) || b.starts_with("qemu-system") || b.starts_with("com.docker.") {
        return Some("dev");
    }
    None
}

pub fn system_name(name: &str, plat: Plat) -> bool {
    let b = base_name(name);
    match plat {
        Plat::Mac => SYSTEM_MAC.contains(&b.as_str()),
        Plat::Win => SYSTEM_WIN.contains(&b.as_str()),
        Plat::Linux => b == "init" || b == "systemd",
    }
}

pub fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn same_start(a: Option<&str>, b: Option<&str>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => !a.trim().is_empty() && !b.trim().is_empty() && collapse(a) == collapse(b),
        _ => false,
    }
}

pub fn self_tree(rows: &[RawProc], self_pid: u32) -> (HashSet<u32>, HashSet<u32>) {
    let mut kids: HashMap<u32, Vec<u32>> = HashMap::new();
    let by: HashMap<u32, &RawProc> = rows.iter().map(|r| (r.pid, r)).collect();
    for r in rows {
        if r.pid != r.ppid {
            kids.entry(r.ppid).or_default().push(r.pid);
        }
    }
    let mut own: HashSet<u32> = HashSet::from([self_pid]);
    let mut stack = vec![self_pid];
    while let Some(p) = stack.pop() {
        for k in kids.get(&p).into_iter().flatten() {
            if own.insert(*k) {
                stack.push(*k);
            }
        }
    }
    let mut parents = HashSet::new();
    let mut cur = by.get(&self_pid).copied();
    while let Some(c) = cur {
        if c.ppid == 0 || own.contains(&c.ppid) || parents.contains(&c.ppid) {
            break;
        }
        parents.insert(c.ppid);
        cur = by.get(&c.ppid).copied();
    }
    (own, parents)
}

pub fn lock_of(row: &RawProc, tree: &(HashSet<u32>, HashSet<u32>), plat: Plat) -> Option<&'static str> {
    if tree.0.contains(&row.pid) {
        return Some("self");
    }
    if tree.1.contains(&row.pid) {
        return Some("parent");
    }
    if row.pid <= 4 || (plat != Plat::Win && row.pid <= 1) || system_name(&row.name, plat) {
        return Some("system");
    }
    None
}

pub fn parse_targets(raw: &Value) -> Option<Vec<(u32, String)>> {
    let list = raw.get("targets")?.as_array()?;
    if list.is_empty() || list.len() > KILL_MAX {
        return None;
    }
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for t in list {
        let o = t.as_object()?;
        let pid = o.get("pid")?.as_f64().filter(|f| f.fract() == 0.0 && *f > 0.0 && *f <= 2_147_483_647.0)? as u32;
        let start = o.get("start")?.as_str().filter(|s| !s.trim().is_empty() && s.encode_utf16().count() <= 64)?;
        if seen.insert(pid) {
            out.push((pid, start.to_owned()));
        }
    }
    Some(out)
}

#[derive(Default)]
pub(super) struct State {
    pub(super) prev: HashMap<String, (f64, f64)>,
    pub(super) rows: HashMap<u32, Row>,
    pub(super) last: Option<Value>,
}

pub struct Service<D: RamDeps> {
    pub deps: D,
    pub(super) state: Mutex<State>,
    pub(super) busy: AtomicBool,
}

pub(super) fn empty_snapshot() -> Value {
    json!({ "at": 0, "ok": false, "totalMem": 0, "freeMem": 0, "cpus": 1, "procs": [] })
}

impl<D: RamDeps> Service<D> {
    pub fn new(deps: D) -> Self {
        Service { deps, state: Mutex::new(State::default()), busy: AtomicBool::new(false) }
    }

    pub fn get(&self, pid: u32) -> Option<Row> {
        lock(&self.state).rows.get(&pid).cloned()
    }

    pub fn snapshot(&self) -> Value {
        let mut st = lock(&self.state);
        let now = self.deps.now();
        if let Some(last) = &st.last {
            if now - last["at"].as_f64().unwrap_or(0.0) < 900.0 {
                return last.clone();
            }
        }
        let raw = self.deps.read();
        let at = self.deps.now();
        let cpus = self.deps.cpus().max(1);
        let mut base = json!({ "at": at, "totalMem": self.deps.total_mem(), "freeMem": self.deps.free_mem(), "cpus": cpus });
        let Some(raw) = raw else {
            base["ok"] = json!(false);
            base["procs"] = json!([]);
            return base;
        };
        let plat = self.deps.plat();
        let tree = self_tree(&raw, self.deps.self_pid());
        let mut next = HashMap::new();
        let mut rows = HashMap::new();
        let mut list: Vec<(Option<u64>, Value)> = Vec::new();
        for r in &raw {
            let key = format!("{}:{}", r.pid, r.start.as_deref().unwrap_or(""));
            let mut cpu: Option<f64> = None;
            if let (Some(ms), Some(_)) = (r.cpu_ms, r.start.as_ref()) {
                if let Some((pms, pat)) = st.prev.get(&key) {
                    if at > *pat {
                        cpu = Some(((ms - pms) / ((at - pat) * cpus as f64) * 100.0).clamp(0.0, 100.0));
                    }
                }
                next.insert(key, (ms, at));
            }
            let lock = if r.start.is_some() { lock_of(r, &tree, plat) } else { lock_of(r, &tree, plat).or(Some("system")) };
            let tag = if lock == Some("self") { Some("self") } else { tag_of(&r.name) };
            let view = json!({ "pid": r.pid, "ppid": r.ppid, "start": r.start.clone().unwrap_or_default(), "name": r.name, "ramBytes": r.ram, "cpu": cpu, "tag": tag, "lock": lock });
            rows.insert(r.pid, Row { pid: r.pid, start: r.start.clone().unwrap_or_default(), name: r.name.clone(), ram: r.ram, lock, view: view.clone() });
            list.push((r.ram, view));
        }
        list.sort_by(|a, b| b.0.map_or(-1i128, |v| v as i128).cmp(&a.0.map_or(-1i128, |v| v as i128)));
        st.prev = next;
        st.rows = rows;
        base["ok"] = json!(true);
        base["procs"] = Value::Array(list.into_iter().map(|(_, v)| v).collect());
        st.last = Some(base.clone());
        base
    }

    pub fn kill(&self, raw: &Value) -> Value {
        let Some(targets) = parse_targets(raw) else { return json!({ "ok": false, "killed": 0, "error": "invalid" }) };
        if self.busy.swap(true, Ordering::SeqCst) {
            return json!({ "ok": false, "killed": 0, "error": "busy" });
        }
        let out = self.kill_inner(&targets);
        self.busy.store(false, Ordering::SeqCst);
        out
    }

    pub(super) fn kill_inner(&self, targets: &[(u32, String)]) -> Value {
        let mut items: Vec<Row> = Vec::new();
        for (pid, start) in targets {
            let Some(row) = self.get(*pid) else { return json!({ "ok": false, "killed": 0, "error": "gone" }) };
            if !same_start(Some(&row.start), Some(start)) {
                return json!({ "ok": false, "killed": 0, "error": "gone" });
            }
            if let Some(l) = row.lock {
                return json!({ "ok": false, "killed": 0, "error": "locked", "lock": l });
            }
            items.push(row);
        }
        let pids: Vec<u32> = items.iter().map(|i| i.pid).collect();
        let before = self.deps.live_starts(&pids);
        if !items.iter().all(|i| same_start(before.get(&i.pid).map(String::as_str), Some(&i.start))) {
            return json!({ "ok": false, "killed": 0, "error": "gone" });
        }
        let lines: Vec<String> = items.iter().map(|i| format!("{}, {}, pid {}", i.name, format_ram(i.ram), i.pid)).collect();
        if !self.deps.confirm(&lines, items.len(), &items[0].name) {
            return json!({ "ok": false, "killed": 0, "error": "cancelled" });
        }
        let live = self.deps.live_starts(&pids);
        let mut killed = 0;
        for i in &items {
            if !same_start(live.get(&i.pid).map(String::as_str), Some(&i.start)) {
                continue;
            }
            if self.deps.kill_tree(i.pid) {
                killed += 1;
            }
        }
        if killed > 0 {
            json!({ "ok": true, "killed": killed })
        } else {
            json!({ "ok": false, "killed": 0, "error": "failed" })
        }
    }

    pub fn handle(&self, channel: &str, a: &Value) -> Value {
        match channel {
            "ccm:diskram-snapshot" => self.snapshot(),
            "ccm:diskram-kill" => self.kill(a),
            _ => empty_snapshot(),
        }
    }
}
