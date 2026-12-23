use std::sync::Arc;

use core_desk::power::awake::Power;
use core_serve::StoreTap;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::Weak;

use super::{Asked, Host, Options, PtyEndpoint, Remote, Welcome, CHANGED};
use crate::sync::lock;
use crate::ui::{Notice, Pick, SaveAs, UserDir};
use crate::workspace::{Caller, WorkspaceAction};
use crate::HostCore;

const ASK_WAIT: std::time::Duration = std::time::Duration::from_secs(4);

pub struct CoreHost {
    core: Weak<HostCore>,
    power: Box<dyn Power>,
}

pub fn theme(look: Option<&Value>) -> Value {
    let Some(obj) = look.and_then(Value::as_object) else { return json!({ "mode": "light", "palette": {} }) };
    let mode = if obj.get("dark") == Some(&Value::Bool(true)) { "dark" } else { "light" };
    let palette: Map<String, Value> = obj.iter().filter(|(k, v)| k.as_str() != "dark" && v.is_string()).map(|(k, v)| (k.clone(), v.clone())).collect();
    json!({ "mode": mode, "palette": palette })
}

impl CoreHost {
    fn core(&self) -> Option<Arc<HostCore>> {
        self.core.upgrade()
    }
}

impl Host for CoreHost {
    fn notify(&self, title: &str, body: &str) {
        if let Some(core) = self.core() {
            core.ui().notify(&Notice::plain(title, body));
        }
    }

    fn telegram(&self, text: &str) {
        let Some(core) = self.core() else { return };
        let args = json!([{ "kind": "remote", "detail": { "text": text } }]);
        let _ = std::thread::Builder::new().name("remote-alert".into()).spawn(move || {
            let _ = core.call_inside("desk:tg-alert", args);
        });
    }

    fn push_allowed(&self, terminal: &str, kind: &str) -> bool {
        match self.core() {
            Some(core) => crate::services::level_gate::terminal_allowed(&core, terminal, crate::services::level_gate::push_kind(kind)),
            None => true,
        }
    }

    fn tap(&self) -> Option<StoreTap> {
        let core = self.core()?;
        let tap = lock(&core.serve).as_ref().and_then(crate::serve::Serve::tap);
        tap
    }

    fn welcome(&self) -> Welcome {
        let Some(core) = self.core() else { return Welcome { version: String::new(), theme: theme(None), locale: "en".into() } };
        let look = lock(&core.look);
        Welcome { version: core.version.clone(), theme: theme(look.state.look.as_ref()), locale: look.locale().to_owned() }
    }

    fn secret_guard(&self) -> bool {
        let raw = self.core().and_then(|c| c.prefs()).and_then(|p| p.get(super::secret_gate::PREF));
        super::secret_gate::enabled(raw.as_deref())
    }

    fn changed(&self, status: Value) {
        if let Some(core) = self.core() {
            core.emit(CHANGED, status);
        }
    }

    fn event(&self, name: &str, payload: Value) {
        if let Some(core) = self.core() {
            core.emit(name, payload);
        }
    }

    fn awake(&self, on: bool) {
        if on {
            self.power.start();
        } else {
            self.power.stop();
        }
    }

    fn ask(&self, action: &str, args: Value) -> Asked {
        let Some(action) = WorkspaceAction::parse(action) else { return Asked::Offline };
        let Some(core) = self.core() else { return Asked::Offline };
        match core.workspace().ask(action, args, &Caller::Phone, ASK_WAIT) {
            crate::Asked::Reply(v) => Asked::Reply(v),
            crate::Asked::Offline => Asked::Offline,
        }
    }

    fn wake(&self, pane: &str) -> bool {
        self.core().is_some_and(|c| !c.workspace_service().wake(&[pane.to_owned()]).is_empty())
    }

    fn pty(&self) -> Option<PtyEndpoint> {
        let ep = self.core()?.pty.endpoint().ok()?;
        Some(PtyEndpoint { url: ep.url, protocol: ep.protocol })
    }

    fn viewer(&self, owner: &str, channel: &str, args: Value, accept: &[String]) -> Value {
        let Some(core) = self.core() else { return json!({ "error": "internal" }) };
        let guard = super::scope::enter(owner, accept);
        let list = args.as_array().map_or(&[][..], Vec::as_slice);
        let raw = if crate::preview::ipc::handles(channel) {
            crate::preview::ipc::dispatch(&core, owner, channel, list)
        } else if crate::adopt::handles(channel) {
            Ok(crate::adopt::dispatch(&core, crate::adopt::plan::Origin::Phone, list))
        } else {
            core.call_inside(channel, args.clone())
        };
        if let Some(need) = guard.finish() {
            return json!({ "needsConfirm": need });
        }
        match raw {
            Ok(v) => json!({ "raw": v }),
            Err(_) => json!({ "error": "internal" }),
        }
    }

    fn viewer_release(&self, owner: &str) {
        if let Some(core) = self.core() {
            crate::preview::ipc::release(&core, owner);
        }
    }

    fn pick_apk(&self) -> Option<PathBuf> {
        let req = Pick { title: None, folder: false, multiple: false, start: None, filters: apk_filter(), create_dirs: false };
        self.core()?.ui().pick(&req)?.into_iter().next()
    }

    fn bundled_apk(&self) -> Option<(PathBuf, String)> {
        let ui = self.core()?.ui();
        let apk = ui.resource("apk/orrery-remote.apk")?;
        let version = ui.resource("apk/version.txt").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        Some((apk, version.trim().to_owned()))
    }

    fn save_apk(&self, src: &Path, suggested_name: &str) -> Result<Option<PathBuf>, String> {
        let Some(core) = self.core() else { return Ok(None) };
        let ui = core.ui();
        let req = SaveAs { title: None, start: ui.user_dir(UserDir::Download), name: Some(suggested_name.to_owned()), filters: apk_filter() };
        let Some(dest) = ui.save_as(&req) else { return Ok(None) };
        std::fs::copy(src, &dest).map_err(|e| e.to_string())?;
        Ok(Some(dest))
    }
}

fn apk_filter() -> Vec<(String, Vec<String>)> {
    vec![("APK".into(), vec!["apk".into()])]
}

pub fn delete_confirm_text(locale: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    if locale.starts_with("vi") {
        ("Xoá relay trên Cloudflare?", "Worker orrery-relay sẽ bị xoá khỏi tài khoản Cloudflare của bạn. Điện thoại đã ghép chỉ còn nối được qua LAN.", "Xoá Worker", "Huỷ")
    } else {
        ("Delete the relay on Cloudflare?", "The orrery-relay Worker will be deleted from your Cloudflare account. Paired phones can then only connect over LAN.", "Delete Worker", "Cancel")
    }
}

pub fn install(core: &Arc<HostCore>) {
    super::phone_ws::clip::use_system(core);
    let dir = core.data_dir.join("remote");
    let host = Arc::new(CoreHost { core: Arc::downgrade(core), power: core_desk::power::native::power() });
    let remote = Remote::new(host, super::keys::store(), dir, Options { mdns: true, ..Options::default() });
    let wanted = remote.wants_on();
    let weak = Arc::downgrade(core);
    remote.set_delete_confirm(Box::new(move || {
        let Some(core) = weak.upgrade() else { return false };
        let (title, detail, ok, cancel) = delete_confirm_text(&core.locale());
        core.ask_ok(title, detail, ok, cancel)
    }));
    if core.remote.set(remote).is_err() {
        eprintln!("[remote] already installed");
        return;
    }
    if wanted {
        let boot = core.clone();
        let _ = std::thread::Builder::new().name("remote-boot".into()).spawn(move || {
            if let Some(r) = boot.remote() {
                r.enable(true);
            }
        });
    }
}

pub fn shutdown(core: &HostCore) {
    if let Some(r) = core.remote() {
        r.shutdown();
    }
}

pub fn is_viewer_owner(owner: &str) -> bool {
    owner.starts_with("remote:")
}

pub fn ask_device(core: &HostCore, owner: &str, needs: &Value) -> bool {
    core.remote().is_some_and(|r| r.ask_device(owner, needs))
}

pub fn viewer_event(core: &HostCore, owner: &str, event: super::VEvent) {
    if let Some(r) = core.remote() {
        r.viewer_event(owner, event);
    }
}

pub fn run_event(core: &HostCore, payload: &Value) {
    if let Some(r) = core.remote() {
        r.run_event(payload);
    }
}

pub fn note_episode(core: &HostCore, msg: &Value) {
    if let Some(r) = core.remote() {
        r.note_episode(msg);
    }
}

pub fn prompts_changed(core: &HostCore, payload: &Value) {
    let count = payload.get("count").and_then(Value::as_u64).unwrap_or(0);
    if let Some(r) = core.remote() {
        if let Some(c) = lock(&r.ctx).clone().filter(|c| c.running.load(std::sync::atomic::Ordering::SeqCst)) {
            c.viewer.push_prompts(count);
        }
    }
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;
