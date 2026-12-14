use core_desk::{Ctx, Desk, DeskEnv, DeskError, DeskIo};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;

struct Host {
    file: PathBuf,
    local: Mutex<Value>,
    restore_ok: bool,
    rejected: Value,
    restored: Mutex<Vec<Value>>,
}

impl DeskIo for Host {
    fn emit(&self, _event: &str, _payload: Value) {}

    fn host(&self, _req: u64, method: &str, params: Value) -> Result<Value, DeskError> {
        Ok(match method {
            "backup.readLocal" => self.local.lock().unwrap().clone(),
            "backup.github" => json!([]),
            "backup.saveDialog" | "backup.openDialog" => json!(self.file.to_string_lossy()),
            "backup.confirmApply" => json!(true),
            "backup.restoreLocal" => {
                self.restored.lock().unwrap().push(params);
                json!({"ok": self.restore_ok, "rejected": self.rejected})
            }
            _ => Value::Null,
        })
    }
}

fn tmp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("core-desk-{name}-{}", core_desk::util::uuid()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn saved() -> Value {
    json!({"ccm.theme": "dark", "ccm.font.ui": "inter", "ccm.workspace.panes": "{}", "ccm.notify.waiting": "1"})
}

fn current() -> Value {
    json!({
        "ccm.theme": "light",
        "ccm.fileIcons": "seti",
        "ccm.minimap": "x".repeat(2 * 1024 * 1024 + 1),
        "ccm.workspace.extra": "1",
        "ccm.backup.tokenReminder": "[]",
        "ccm.github.token": "t"
    })
}

fn apply_with(restore_ok: bool) -> (Value, Vec<Value>) {
    apply_rejecting(restore_ok, json!([]))
}

fn apply_rejecting(restore_ok: bool, rejected: Value) -> (Value, Vec<Value>) {
    let dir = tmp("restore");
    let host = Host { file: dir.join("b.json"), local: Mutex::new(saved()), restore_ok, rejected, restored: Mutex::new(vec![]) };
    let env = DeskEnv { data_dir: dir.clone(), app_version: "1.2.3".into(), documents_dir: dir.clone(), ..DeskEnv::default() };
    let desk = Desk::standard(&env);
    let ctx = Ctx::new(&host, 1);
    assert_eq!(desk.dispatch_with(&ctx, "ccm:backup-export", json!([])).unwrap()["ok"], json!(true));
    let token = desk.dispatch_with(&ctx, "ccm:backup-pick", json!([])).unwrap()["token"].as_str().unwrap().to_string();
    *host.local.lock().unwrap() = current();
    let out = desk.dispatch_with(&ctx, "ccm:backup-apply", json!([token, ["appearance"]])).unwrap();
    let _ = std::fs::remove_dir_all(dir);
    let calls = host.restored.lock().unwrap().clone();
    (out, calls)
}

#[test]
fn restore_writes_the_picked_sections_through_the_host_and_never_the_page() {
    let (out, calls) = apply_with(true);
    assert_eq!(out, json!({"ok": true, "local": {}, "github": [], "stored": true}));
    assert_eq!(calls, vec![json!({"sets": {"ccm.font.ui": "inter", "ccm.theme": "dark"}})]);
}

#[test]
fn restore_falls_back_to_the_page_when_the_host_cannot_store() {
    let (out, calls) = apply_with(false);
    assert_eq!(out, json!({"ok": true, "local": {"ccm.font.ui": "inter", "ccm.theme": "dark"}, "github": []}));
    assert_eq!(calls.len(), 1);
}

#[test]
fn keys_the_host_rejects_stay_with_the_page_so_the_backup_value_is_not_lost() {
    let (out, calls) = apply_rejecting(true, json!(["ccm.font.ui", "ccm.notThere"]));
    assert_eq!(out, json!({"ok": true, "local": {"ccm.font.ui": "inter"}, "github": [], "stored": true}));
    assert_eq!(calls.len(), 1);
}
