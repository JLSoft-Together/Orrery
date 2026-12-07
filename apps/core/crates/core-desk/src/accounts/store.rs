use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::{json, Map, Value};

use super::{home_path, valid_id, Provider};
use crate::util::write_atomic;

pub const FILE: &str = "accounts.json";
pub const BROKEN_SUFFIX: &str = ".broken";
pub const ID_LEN: usize = 8;
pub const PICK_AUTO: &str = "auto";
pub const PICK_SYSTEM: &str = "system";

static STORE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub email: String,
    pub added_at: f64,
    pub plan: Option<String>,
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub pick: String,
    pub last_picked: String,
    pub list: Vec<Entry>,
}

impl Default for Group {
    fn default() -> Self {
        Group { pick: PICK_SYSTEM.into(), last_picked: PICK_SYSTEM.into(), list: Vec::new() }
    }
}

impl Group {
    pub fn has(&self, id: &str) -> bool {
        self.list.iter().any(|e| e.id == id)
    }

    pub fn resolved(&self) -> Option<&str> {
        let pick = if self.pick == PICK_AUTO { self.last_picked.as_str() } else { self.pick.as_str() };
        (pick != PICK_SYSTEM && self.has(pick)).then_some(pick)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Accounts {
    pub claude: Group,
    pub codex: Group,
}

impl Accounts {
    pub fn group(&self, p: Provider) -> &Group {
        match p {
            Provider::Claude => &self.claude,
            Provider::Codex => &self.codex,
        }
    }

    pub fn group_mut(&mut self, p: Provider) -> &mut Group {
        match p {
            Provider::Claude => &mut self.claude,
            Provider::Codex => &mut self.codex,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Loaded {
    pub accounts: Accounts,
    pub broken: bool,
}

fn str_of(o: &Map<String, Value>, k: &str) -> Option<String> {
    o.get(k).and_then(Value::as_str).map(str::to_string)
}

fn entry_from(v: &Value) -> Option<Entry> {
    let o = v.as_object()?;
    let id = str_of(o, "id").filter(|i| valid_id(i))?;
    let mut extra = o.clone();
    for k in ["id", "email", "addedAt", "plan"] {
        extra.shift_remove(k);
    }
    Some(Entry {
        id,
        email: str_of(o, "email").unwrap_or_default(),
        added_at: o.get("addedAt").and_then(Value::as_f64).unwrap_or(0.0),
        plan: str_of(o, "plan"),
        extra,
    })
}

fn pick_ok(p: &str) -> bool {
    p == PICK_AUTO || p == PICK_SYSTEM || valid_id(p)
}

fn group_from(v: Option<&Value>) -> Option<Group> {
    let Some(v) = v else { return Some(Group::default()) };
    let o = v.as_object()?;
    let list = match o.get("list") {
        Some(Value::Array(a)) => a.iter().filter_map(entry_from).collect(),
        None => Vec::new(),
        Some(_) => return None,
    };
    let pick = str_of(o, "pick").filter(|p| pick_ok(p)).unwrap_or_else(|| PICK_SYSTEM.into());
    let last_picked = str_of(o, "lastPicked").filter(|p| p != PICK_AUTO && pick_ok(p)).unwrap_or_else(|| PICK_SYSTEM.into());
    Some(Group { pick, last_picked, list })
}

pub fn parse(text: &str) -> Option<Accounts> {
    let v: Value = serde_json::from_str(text).ok()?;
    let o = v.as_object()?;
    if o.get("version").and_then(Value::as_u64) != Some(1) {
        return None;
    }
    Some(Accounts { claude: group_from(o.get("claude"))?, codex: group_from(o.get("codex"))? })
}

fn entry_json(e: &Entry) -> Value {
    let mut o = Map::new();
    o.insert("id".into(), json!(e.id));
    o.insert("email".into(), json!(e.email));
    o.insert("addedAt".into(), json!(e.added_at));
    if let Some(p) = &e.plan {
        o.insert("plan".into(), json!(p));
    }
    for (k, v) in &e.extra {
        o.insert(k.clone(), v.clone());
    }
    Value::Object(o)
}

fn group_json(g: &Group) -> Value {
    json!({ "pick": g.pick, "lastPicked": g.last_picked, "list": g.list.iter().map(entry_json).collect::<Vec<_>>() })
}

pub fn to_json(a: &Accounts) -> Value {
    json!({ "version": 1, "claude": group_json(&a.claude), "codex": group_json(&a.codex) })
}

pub fn new_id() -> String {
    const ABC: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut raw = [0u8; ID_LEN];
    if getrandom::fill(&mut raw).is_err() {
        let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0) ^ u128::from(std::process::id());
        for (i, b) in raw.iter_mut().enumerate() {
            *b = (n >> (i * 8)) as u8;
        }
    }
    raw.iter().map(|b| ABC[*b as usize % ABC.len()] as char).collect()
}

#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(accounts_dir: impl Into<PathBuf>) -> Self {
        Store { dir: accounts_dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn file(&self) -> PathBuf {
        self.dir.join(FILE)
    }

    pub fn active_file(&self, p: Provider) -> PathBuf {
        self.dir.join(format!("{}.active", p.as_str()))
    }

    pub fn home_of(&self, p: Provider, id: &str) -> Option<PathBuf> {
        home_path(&self.dir, p, id)
    }

    pub fn load(&self) -> Loaded {
        let path = self.file();
        let Ok(text) = fs::read_to_string(&path) else {
            return Loaded { accounts: Accounts::default(), broken: fs::symlink_metadata(&path).is_ok() };
        };
        match parse(&text) {
            Some(accounts) => Loaded { accounts, broken: false },
            None => {
                let broken = self.dir.join(format!("{FILE}{BROKEN_SUFFIX}"));
                let _ = fs::copy(&path, broken);
                Loaded { accounts: Accounts::default(), broken: true }
            }
        }
    }

    pub fn save(&self, a: &Accounts) -> io::Result<()> {
        let text = serde_json::to_string_pretty(&to_json(a)).map_err(io::Error::other)?;
        write_atomic(&self.file(), &format!("{text}\n"))?;
        for p in Provider::ALL {
            self.write_active(a, p)?;
        }
        Ok(())
    }

    pub fn write_active(&self, a: &Accounts, p: Provider) -> io::Result<()> {
        let line = a.group(p).resolved().and_then(|id| self.home_of(p, id)).map(|h| h.to_string_lossy().into_owned()).unwrap_or_default();
        let path = self.active_file(p);
        if fs::read_to_string(&path).ok().as_deref().map(str::trim_end) == Some(line.as_str()) {
            return Ok(());
        }
        write_atomic(&path, &format!("{line}\n"))
    }

    pub fn update<R>(&self, f: impl FnOnce(&mut Accounts) -> (R, bool)) -> io::Result<R> {
        let _guard = STORE_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let mut a = self.load().accounts;
        let (out, changed) = f(&mut a);
        if changed {
            self.save(&a)?;
        }
        Ok(out)
    }

    pub fn add_entry(&self, p: Provider, email: &str, plan: Option<&str>, now_ms: f64) -> io::Result<Entry> {
        self.update(|a| {
            let g = a.group_mut(p);
            let mut id = new_id();
            while g.has(&id) {
                id = new_id();
            }
            let e = Entry { id, email: email.to_string(), added_at: now_ms, plan: plan.map(str::to_string), extra: Map::new() };
            g.list.push(e.clone());
            (e, true)
        })
    }

    pub fn remove_entry(&self, p: Provider, id: &str) -> io::Result<bool> {
        self.update(|a| {
            let g = a.group_mut(p);
            let before = g.list.len();
            g.list.retain(|e| e.id != id);
            if g.list.len() == before {
                return (false, false);
            }
            if g.pick == id {
                g.pick = PICK_SYSTEM.into();
            }
            if g.last_picked == id {
                g.last_picked = PICK_SYSTEM.into();
            }
            (true, true)
        })
    }

    pub fn set_pick(&self, p: Provider, pick: &str) -> io::Result<bool> {
        self.update(|a| {
            let g = a.group_mut(p);
            if !(pick == PICK_AUTO || pick == PICK_SYSTEM || g.has(pick)) {
                return (false, false);
            }
            g.pick = pick.to_string();
            if pick != PICK_AUTO {
                g.last_picked = pick.to_string();
            }
            (true, true)
        })
    }

    pub fn set_last_picked(&self, p: Provider, id: &str) -> io::Result<bool> {
        self.update(|a| {
            let g = a.group_mut(p);
            if id != PICK_SYSTEM && !g.has(id) {
                return (false, false);
            }
            if g.last_picked == id {
                return (true, false);
            }
            g.last_picked = id.to_string();
            (true, true)
        })
    }
}
