use super::commands::{CoreCommand, SessionCommands};
use super::prefs::Prefs;
use core_vm::settings::NOTIFY_ROWS;
use gpui::{App, Global};
use serde_json::{Map, Value, json};
use std::sync::Arc;

pub type Flags = Vec<(String, bool)>;

pub struct FlagLink(pub Arc<dyn Fn(Flags) + Send + Sync>);

impl Global for FlagLink {}

const CORE_FLAGS: [&str; 8] = ["notifyEnable", "break", "clickMenu", "menuToast", "bugReportNudge", "secretGuard", "shell", "compactAuto"];

pub fn core_flags(p: &Prefs) -> Flags {
    CORE_FLAGS.iter().filter_map(|id| super::pref_defs::def(id).map(|d| (d.key.to_owned(), p.flag(id)))).collect()
}

pub struct NotifyLink(pub Arc<dyn SessionCommands>);

impl Global for NotifyLink {}

fn toast_id(kind: &str) -> String {
    let mut c = kind.chars();
    c.next().map(|f| format!("toast{}{}", f.to_uppercase(), c.as_str())).unwrap_or_default()
}

fn quiet(p: &Prefs) -> Value {
    json!({ "enabled": p.flag("quiet"), "from": p.time("quietFrom"), "to": p.time("quietTo") })
}

pub fn patch(before: &Prefs, after: &Prefs) -> Option<Value> {
    let mut out = Map::new();
    if before.flag("toast") != after.flag("toast") {
        out.insert("toast".into(), json!(after.flag("toast")));
    }
    let kinds: Map<String, Value> =
        NOTIFY_ROWS.iter().map(|r| (r.kind, toast_id(r.kind))).filter(|(_, id)| before.flag(id) != after.flag(id)).map(|(k, id)| (k.to_owned(), json!(after.flag(&id)))).collect();
    if !kinds.is_empty() {
        out.insert("kinds".into(), Value::Object(kinds));
    }
    if quiet(before) != quiet(after) {
        out.insert("quiet".into(), quiet(after));
    }
    for (id, key) in [("stuck", "stuckMinutes"), ("idle", "idleMinutes")] {
        if before.count(id) != after.count(id) {
            out.insert(key.into(), json!(after.count(id)));
        }
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

pub fn mirror(p: &mut Prefs, settings: &Value) {
    match settings["toast"].as_str() {
        Some("on") => p.set_flag("toast", true),
        Some("off") => p.set_flag("toast", false),
        _ => {}
    }
    for r in NOTIFY_ROWS.iter() {
        if let Some(on) = settings["kinds"][r.kind].as_bool() {
            p.set_flag(&toast_id(r.kind), on);
        }
    }
    let q = &settings["quiet"];
    if let Some(on) = q["enabled"].as_bool() {
        p.set_flag("quiet", on);
    }
    for (id, key) in [("quietFrom", "from"), ("quietTo", "to")] {
        if let Some(v) = q[key].as_str() {
            p.set_time(id, v);
        }
    }
    for (id, key) in [("stuck", "stuckMinutes"), ("idle", "idleMinutes")] {
        if let Some(v) = settings[key].as_u64() {
            p.set_count(id, v);
        }
    }
}

pub const LOCALE: &str = "ccm:locale";

fn push_locale(before: &Prefs, after: &Prefs, cx: &App) {
    let Some(locale) = after.locale.clone().filter(|l| before.locale.as_ref() != Some(l)) else { return };
    let hub = super::channels::hub(cx);
    cx.background_executor()
        .spawn(async move {
            let _ = hub.call(LOCALE, &[json!(locale)]);
        })
        .detach();
}

pub fn push(before: &Prefs, after: &Prefs, cx: &App) {
    push_locale(before, after, cx);
    let flags = core_flags(after);
    if let Some(link) = cx.try_global::<FlagLink>().filter(|_| flags != core_flags(before)) {
        (link.0)(flags);
    }
    let Some(link) = cx.try_global::<NotifyLink>() else { return };
    if let Some(patch) = patch(before, after) {
        link.0.send(CoreCommand::Notify(patch));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::commands::RecordingCommands;
    use crate::vm::prefs_store::{self, PrefsStore};
    use gpui::TestAppContext;

    fn settings(done: bool) -> Value {
        json!({ "toast": "off", "kinds": { "done": done, "waiting": true }, "quiet": { "enabled": true, "from": "23:00", "to": "06:30" }, "stuckMinutes": 15, "idleMinutes": 30 })
    }

    #[test]
    fn every_row_has_a_pref() {
        for r in NOTIFY_ROWS.iter() {
            assert!(crate::vm::pref_defs::def(&toast_id(r.kind)).is_some(), "{}", r.kind);
        }
    }

    #[test]
    fn core_settings_reach_the_prefs_and_give_no_patch_back() {
        let mut p = Prefs::default();
        mirror(&mut p, &settings(false));
        assert!(!p.flag("toast") && !p.flag("toastDone") && p.flag("toastWaiting") && p.flag("quiet"));
        assert_eq!((p.time("quietFrom"), p.time("quietTo"), p.count("stuck"), p.count("idle")), ("23:00".into(), "06:30".into(), 15, 30));
        let again = p.clone();
        mirror(&mut p, &settings(false));
        assert_eq!(patch(&again, &p), None);
        mirror(&mut p, &json!({ "toast": "unsupported", "kinds": null }));
        assert_eq!(p, again);
    }

    #[gpui::test]
    fn a_settings_switch_is_sent_to_the_core_but_a_core_update_is_not_echoed(cx: &mut TestAppContext) {
        let sent = Arc::new(RecordingCommands::default());
        let link = sent.clone();
        cx.update(|cx| {
            cx.set_global(PrefsStore::memory(Prefs::default()));
            cx.set_global(NotifyLink(link));
            prefs_store::mirror_notify(cx, &settings(false));
            assert!(sent.sent().is_empty());
            prefs_store::update(cx, |p| p.set_flag("toastDone", true));
            prefs_store::update(cx, |p| p.set_flag("sound", false));
        });
        let all = sent.sent();
        assert_eq!(all, [CoreCommand::Notify(json!({ "kinds": { "done": true } }))]);
        let wire: Value = serde_json::from_str(&all[0].to_json()).unwrap_or_default();
        assert_eq!(wire, json!({ "type": crate::vm::dto::NOTIFY_UPDATE, "kinds": { "done": true } }));
    }

    #[test]
    fn core_flags_carry_the_eight_switches_with_their_storage_keys() {
        let mut p = Prefs::default();
        for id in CORE_FLAGS {
            p.set_flag(id, false);
        }
        let flags = core_flags(&p);
        assert_eq!(flags.len(), 8);
        assert!(flags.iter().all(|(k, on)| k.starts_with("ccm.") && !on));
        assert!(flags.iter().any(|(k, _)| k == "ccm.secretGuard"));
    }

    #[gpui::test]
    fn only_a_changed_switch_reaches_the_core(cx: &mut TestAppContext) {
        let got: Arc<std::sync::Mutex<Vec<Flags>>> = Arc::default();
        let seen = got.clone();
        cx.update(|cx| {
            cx.set_global(PrefsStore::memory(Prefs::default()));
            cx.set_global(FlagLink(Arc::new(move |f| seen.lock().unwrap().push(f))));
            prefs_store::update(cx, |p| p.set_flag("clash", false));
            prefs_store::update(cx, |p| p.set_flag("clickMenu", false));
        });
        let got = got.lock().unwrap();
        assert_eq!(got.len(), 1);
        assert!(got[0].contains(&("ccm.clickMenu".to_owned(), false)));
        assert!(got[0].contains(&("ccm.secretGuard".to_owned(), true)));
    }
}
