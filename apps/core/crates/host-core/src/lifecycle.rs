use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use serde_json::{json, Value};

use core_desk::bridge::install::BRIDGE_EXE;

use crate::core::HostCore;
use crate::hosts::confirm::E2E_CONFIRM;
use crate::sync::lock;
use crate::ui::{Confirm, DialogKind};
use crate::workspace::page::{ask_editors, ask_to_save, DRAFT_FLUSH_EVENT};

pub use crate::workspace::page::save_reply_key;

const CENSUS_WAIT: Duration = Duration::from_secs(3);
pub const SAVE_WAIT: Duration = Duration::from_secs(15);
static SAVE_SEQ: AtomicU64 = AtomicU64::new(0);
const DRAFT_FLUSH_WAIT: Duration = Duration::from_secs(1);

pub struct QuitText {
    en: bool,
}

impl QuitText {
    pub fn of(locale: &str) -> QuitText {
        QuitText { en: locale == "en" }
    }

    pub fn title(&self, n: usize) -> String {
        match (self.en, n) {
            (true, 0) => "Quit and close the open terminals?".into(),
            (true, 1) => "Quit and close 1 terminal?".into(),
            (true, n) => format!("Quit and close {n} terminals?"),
            (false, 0) => "Thoát và đóng các terminal đang mở?".into(),
            (false, n) => format!("Thoát và đóng {n} terminal?"),
        }
    }

    pub fn detail(&self) -> &'static str {
        if self.en { "These terminals run inside Orrery and stop when it quits:" } else { "Các terminal này chạy bên trong Orrery và sẽ dừng khi thoát:" }
    }

    pub fn confirm(&self) -> &'static str {
        if self.en { "Quit" } else { "Thoát" }
    }

    pub fn cancel(&self) -> &'static str {
        if self.en { "Cancel" } else { "Huỷ" }
    }

    pub fn runs_title(&self, n: usize) -> String {
        match (self.en, n) {
            (true, 1) => "Quit and stop 1 running app?".into(),
            (true, n) => format!("Quit and stop {n} running apps?"),
            (false, n) => format!("Thoát và dừng {n} app đang chạy?"),
        }
    }

    pub fn runs(&self) -> &'static str {
        if self.en {
            "Running from Orrery (stopped on quit, the app on the device keeps its data):"
        } else {
            "Đang chạy từ Orrery (sẽ dừng khi thoát, dữ liệu app trên thiết bị giữ nguyên):"
        }
    }

    pub fn unsaved_title(&self, n: usize) -> String {
        match (self.en, n) {
            (true, 1) => "Save changes to 1 file before quitting?".into(),
            (true, n) => format!("Save changes to {n} files before quitting?"),
            (false, n) => format!("Lưu thay đổi của {n} file trước khi thoát?"),
        }
    }

    pub fn unsaved_detail(&self) -> &'static str {
        if self.en { "Edited in Orrery and not saved yet:" } else { "Đã sửa trong Orrery và chưa lưu:" }
    }

    pub fn save(&self) -> &'static str {
        if self.en { "Save" } else { "Lưu" }
    }

    pub fn discard(&self) -> &'static str {
        if self.en { "Don't save" } else { "Không lưu" }
    }

    pub fn save_failed(&self) -> &'static str {
        if self.en {
            "Some files could not be saved. Quitting was cancelled; check the file tabs."
        } else {
            "Có file không lưu được. Đã huỷ thoát; xem lại các tab file."
        }
    }
}

#[derive(Default)]
pub struct LifeState {
    previous: OnceLock<bool>,
    pages: Mutex<Vec<String>>,
    confirming: AtomicBool,
    save_wait_ms: AtomicU64,
}

struct Confirming<'a>(&'a AtomicBool);

impl Drop for Confirming<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_default()
}

pub fn short(p: &str, home: &Path) -> String {
    if home.as_os_str().is_empty() {
        return p.to_owned();
    }
    match Path::new(p).strip_prefix(home) {
        Ok(rel) if rel.as_os_str().is_empty() => "~".into(),
        Ok(rel) => Path::new("~").join(rel).to_string_lossy().into_owned(),
        Err(_) => p.to_owned(),
    }
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn alive_panes(census: &[Value]) -> Vec<Value> {
    census.iter().filter(|s| s.get("alive") != Some(&Value::Bool(false))).cloned().collect()
}

pub fn quit_prompt(t: &QuitText, census: Option<&[Value]>, runs: &[Value], home: &Path) -> Option<(String, String)> {
    let live = census.map(alive_panes);
    if live.as_ref().is_some_and(Vec::is_empty) && runs.is_empty() {
        return None;
    }
    let live = live.unwrap_or_default();
    let terms = census.is_none() || !live.is_empty();
    let lines: Vec<String> = live.iter().map(|s| format!("• {} - {}", text(s, "preset"), short(text(s, "cwd"), home))).collect();
    let run_lines: Vec<String> = runs
        .iter()
        .map(|r| {
            let device = text(r, "deviceName");
            let to = if device.is_empty() { String::new() } else { format!(" → {device}") };
            format!("• {}{to} - {}", text(r, "configName"), short(text(r, "cwd"), home))
        })
        .collect();
    let mut detail = Vec::new();
    if terms {
        detail.push(if lines.is_empty() { t.detail().to_owned() } else { format!("{}\n{}", t.detail(), lines.join("\n")) });
    }
    if !run_lines.is_empty() {
        detail.push(format!("{}\n{}", t.runs(), run_lines.join("\n")));
    }
    let message = if terms { t.title(live.len()) } else { t.runs_title(runs.len()) };
    Some((message, detail.join("\n\n")))
}

pub fn unsaved_prompt(t: &QuitText, files: &[Value]) -> (String, String) {
    let lines: Vec<String> = files.iter().map(|f| format!("• {} - {}", text(f, "name"), text(f, "path"))).collect();
    (t.unsaved_title(files.len()), format!("{}\n{}", t.unsaved_detail(), lines.join("\n")))
}

#[derive(Debug, PartialEq, Eq)]
pub enum Unsaved {
    Save,
    Discard,
    Cancel,
}

pub fn unsaved_request(t: &QuitText, files: &[Value]) -> Confirm {
    let (title, detail) = unsaved_prompt(t, files);
    Confirm { title, detail, buttons: vec![t.save().into(), t.discard().into(), t.cancel().into()], cancel: 2, kind: DialogKind::Warning }
}

pub fn unsaved_choice(index: usize) -> Unsaved {
    match index {
        0 => Unsaved::Save,
        1 => Unsaved::Discard,
        _ => Unsaved::Cancel,
    }
}

pub fn page_of(labels: &mut Vec<String>, label: &str) -> u64 {
    match labels.iter().position(|l| l == label) {
        Some(i) => i as u64 + 1,
        None => {
            labels.push(label.to_owned());
            labels.len() as u64
        }
    }
}

pub fn label_of(labels: &[String], page: u64) -> Option<String> {
    labels.get(usize::try_from(page).ok()?.checked_sub(1)?).cloned()
}

pub fn page_ids(state: &Value) -> Vec<u64> {
    state["pages"].as_array().map(|a| a.iter().filter_map(Value::as_u64).collect()).unwrap_or_default()
}

pub fn unclean_of(reply: &Value) -> Option<bool> {
    reply.get("unclean").and_then(Value::as_bool)
}

pub fn migrate_args(next: &Value) -> Option<Value> {
    next["statusline"].as_str().filter(|s| s.contains(BRIDGE_EXE))?;
    Some(json!([{ "statusline": next["statusline"], "hook": next["hook"] }]))
}

pub fn moved(reply: &Value) -> bool {
    reply.get("result").and_then(Value::as_str).is_some_and(|r| r != "none")
}

fn e2e_unsaved() -> Option<Unsaved> {
    let answer = std::env::var(E2E_CONFIRM).ok()?;
    Some(if answer == "ok" { Unsaved::Save } else { Unsaved::Cancel })
}

impl HostCore {
    pub fn editor_dirty(&self, label: &str, files: &Value, auto_save: &Value) {
        let page = page_of(&mut lock(&self.life.pages), label);
        if let Err(e) = self.call_inside("desk:editor-dirty", json!([page, files, auto_save])) {
            eprintln!("[host] editor dirty: {e}");
        }
    }

    fn page_alive(&self, label: &str) -> bool {
        self.page().is_none_or(|p| p.page_alive(label))
    }

    fn editor_state(&self) -> (Vec<Value>, bool, Vec<String>) {
        let read = || self.call_inside("desk:editor-state", json!([])).unwrap_or(Value::Null);
        let mut state = read();
        let labels = lock(&self.life.pages).clone();
        let gone: Vec<u64> = page_ids(&state).into_iter().filter(|p| label_of(&labels, *p).is_none_or(|l| !self.page_alive(&l))).collect();
        if !gone.is_empty() {
            for p in gone {
                let _ = self.call_inside("desk:editor-forget", json!([p]));
            }
            state = read();
        }
        let files = state["files"].as_array().cloned().unwrap_or_default();
        let pages = page_ids(&state).into_iter().filter_map(|p| label_of(&labels, p)).collect();
        (files, state["autoSave"] == Value::Bool(true), pages)
    }

    fn save_wait(&self) -> Duration {
        match self.life.save_wait_ms.load(Ordering::SeqCst) {
            0 => SAVE_WAIT,
            ms => Duration::from_millis(ms),
        }
    }

    #[cfg(test)]
    pub(crate) fn set_save_wait(&self, wait: Duration) {
        self.life.save_wait_ms.store(wait.as_millis() as u64, Ordering::SeqCst);
    }

    fn save_all(&self, labels: &[String]) -> bool {
        let wait = self.save_wait();
        match self.page() {
            Some(page) => page.save_editors(labels, wait),
            None if self.is_native() => ask_to_save(self, &SAVE_SEQ, labels, wait),
            None => self.workspace().save_all_editors(wait),
        }
    }

    pub(crate) fn flush_drafts(&self) {
        if !self.is_native() || self.ui().is_ui_thread() {
            return;
        }
        let (files, _, pages) = self.editor_state();
        if !files.is_empty() {
            ask_editors(self, DRAFT_FLUSH_EVENT, &SAVE_SEQ, &pages, DRAFT_FLUSH_WAIT);
        }
    }

    pub(crate) fn may_leave(&self) -> bool {
        if self.life.confirming.swap(true, Ordering::SeqCst) {
            return false;
        }
        let _busy = Confirming(&self.life.confirming);
        self.confirm_unsaved(&QuitText::of(&self.locale()))
    }

    fn save_failed(&self, t: &QuitText) {
        if std::env::var(E2E_CONFIRM).is_ok() {
            return;
        }
        let req = Confirm { title: t.save_failed().into(), detail: String::new(), buttons: vec![t.cancel().into()], cancel: 0, kind: DialogKind::Error };
        let _ = self.ui().confirm(&req);
    }

    fn confirm_unsaved(&self, t: &QuitText) -> bool {
        let (files, auto, pages) = self.editor_state();
        if files.is_empty() {
            return true;
        }
        if auto && self.save_all(&pages) {
            return true;
        }
        let answer = e2e_unsaved().unwrap_or_else(|| unsaved_choice(self.confirm(&unsaved_request(t, &files))));
        match answer {
            Unsaved::Discard => true,
            Unsaved::Cancel => false,
            Unsaved::Save => {
                if self.save_all(&pages) {
                    return true;
                }
                self.save_failed(t);
                false
            }
        }
    }

    fn live_runs(&self) -> Vec<Value> {
        let all = self.call_inside("desk:run-sessions", Value::Null).unwrap_or(Value::Null);
        all.as_array().map(|a| a.iter().filter(|s| core_desk::run::sessions::is_live(text(s, "state"))).cloned().collect()).unwrap_or_default()
    }

    fn ask_quit(&self) -> bool {
        let t = QuitText::of(&self.locale());
        if !self.confirm_unsaved(&t) {
            return false;
        }
        let census = self.pty.census(CENSUS_WAIT);
        let runs = self.live_runs();
        let Some((message, detail)) = quit_prompt(&t, census.as_deref(), &runs, &home()) else { return true };
        self.ask_ok(&message, detail.as_str(), t.confirm(), t.cancel())
    }

    pub fn confirm_quit(self: &Arc<Self>, done: impl FnOnce(bool) + Send + 'static) -> bool {
        if self.quitting.load(Ordering::SeqCst) || self.life.confirming.swap(true, Ordering::SeqCst) {
            return false;
        }
        let core = self.clone();
        let spawned = std::thread::Builder::new().name("quit-confirm".into()).spawn(move || {
            let ok = {
                let _busy = Confirming(&core.life.confirming);
                core.ask_quit()
            };
            done(ok);
        });
        if let Err(e) = spawned {
            self.life.confirming.store(false, Ordering::SeqCst);
            eprintln!("[host] quit confirm: {e}");
            return false;
        }
        true
    }

    pub fn previous_unclean(&self) -> Option<bool> {
        self.life.previous.get().copied()
    }

    pub fn boot_run(&self) {
        match self.call_inside("desk:run-boot", json!([])) {
            Ok(v) => {
                if let Some(u) = unclean_of(&v) {
                    let _ = self.life.previous.set(u);
                }
            }
            Err(e) => eprintln!("[host] run boot: {e}"),
        }
    }

    pub fn clean_desk(&self) {
        for channel in ["desk:run-clean", "desk:tg-stop"] {
            if let Err(e) = self.call_inside(channel, json!([])) {
                eprintln!("[host] {channel}: {e}");
            }
        }
    }

    pub fn migrate_bridges(self: &Arc<Self>) {
        let core = Arc::downgrade(self);
        let spawned = std::thread::Builder::new().name("bridge-migrate".into()).spawn(move || {
            let Some(core) = core.upgrade() else { return };
            let Some(args) = migrate_args(&crate::hosts::extra::bridge_commands(&core)) else { return };
            match core.call_inside("desk:bridge-migrate", args) {
                Ok(v) if moved(&v) => eprintln!("[host] bridge entries in settings.json moved to orrery-bridge: {v}"),
                Ok(_) => {}
                Err(e) => eprintln!("[host] bridge migrate failed: {e}"),
            }
        });
        if let Err(e) = spawned {
            eprintln!("[host] bridge migrate: {e}");
        }
    }
}

#[cfg(test)]
mod tests;
