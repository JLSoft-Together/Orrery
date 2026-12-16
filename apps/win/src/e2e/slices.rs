use crate::app::root::Root;
use crate::os::tray_menu::{MenuItemModel, event_of};
use crate::vm::prefs_store;
use e2e_proto::{ErrorBody, ErrorCode};
use gpui::{App, WindowHandle};
use serde_json::{Value, json};

use super::probe;

pub const SLICES: [&str; 4] = ["snapshot", "prefs", "page", "counts"];

pub fn vm(handle: WindowHandle<Root>, slice: &str, cx: &mut App) -> Result<Value, ErrorBody> {
    let gone = || ErrorBody::new(ErrorCode::NotFound, "window gone");
    match slice {
        "prefs" => serde_json::to_value(prefs_store::get(cx)).map_err(|e| ErrorBody::bad_args(e.to_string())),
        "snapshot" | "page" | "counts" => {
            let root = handle.entity(cx).map_err(|_| gone())?;
            let vm_entity = root.read(cx).vm().clone();
            let page = format!("{:?}", root.read(cx).page()).to_lowercase();
            let snap = vm_entity.read(cx).state.to_snapshot();
            match slice {
                "page" => Ok(json!({"page": page})),
                "counts" => Ok(json!({"terminals": snap.terminals.len(), "agents": snap.agents.len(), "activity": snap.activity.len(), "page": page})),
                _ => serde_json::to_value(&snap).map_err(|e| ErrorBody::bad_args(e.to_string())),
            }
        }
        other => Err(ErrorBody::bad_args(format!("unknown slice {other}, known: {}", SLICES.join(", ")))),
    }
}

pub fn item_json(i: &MenuItemModel) -> Value {
    match i {
        MenuItemModel::Header { id, label } => json!({"id": id, "label": label, "kind": "header", "enabled": false}),
        MenuItemModel::Entry { id, label, enabled } => json!({"id": id, "label": label, "kind": "entry", "enabled": enabled}),
        MenuItemModel::Check { id, label, enabled, checked } => json!({"id": id, "label": label, "kind": "check", "enabled": enabled, "checked": checked}),
        MenuItemModel::Separator => json!({"kind": "separator"}),
    }
}

pub fn status_item(op: &str, id: Option<&str>) -> Result<Value, ErrorBody> {
    let view = probe::tray().ok_or_else(|| ErrorBody::unsupported("no tray view applied yet"))?;
    match op {
        "read" => Ok(json!({"title": view.tooltip, "items": view.items.iter().map(item_json).collect::<Vec<_>>(), "badge": probe::badge()})),
        "click" => {
            let id = id.ok_or_else(|| ErrorBody::bad_args("click needs id"))?;
            let item = view
                .items
                .iter()
                .find(|i| matches!(i, MenuItemModel::Header { id: x, .. } | MenuItemModel::Entry { id: x, .. } | MenuItemModel::Check { id: x, .. } if x == id))
                .ok_or_else(|| ErrorBody::new(ErrorCode::NotFound, format!("no tray item {id}")))?;
            let ev = event_of(item).ok_or_else(|| ErrorBody::new(ErrorCode::Disabled, format!("tray item {id} has no action")))?;
            crate::boot::single::sender().try_send(ev).map_err(|e| ErrorBody::bad_args(e.to_string()))?;
            Ok(json!({"title": view.tooltip, "items": [], "badge": probe::badge()}))
        }
        other => Err(ErrorBody::bad_args(format!("bad op {other}"))),
    }
}

pub fn notify_log(since: Option<u64>) -> Value {
    let rows: Vec<Value> = probe::notices_since(since.unwrap_or(0)).into_iter().map(|e| json!({"seq": e.seq, "kind": e.kind, "title": e.title, "body": e.body, "masked": true})).collect();
    Value::Array(rows)
}

pub fn answer(dialog: &str, value: Value) -> Result<Value, ErrorBody> {
    if dialog.is_empty() {
        return Err(ErrorBody::bad_args("dialog is empty"));
    }
    probe::push_answer(dialog, value);
    Ok(json!({"pending": probe::pending_answers()}))
}

pub fn prefs_get(key: &str, cx: &App) -> Result<Value, ErrorBody> {
    let v = serde_json::to_value(prefs_store::get(cx)).map_err(|e| ErrorBody::bad_args(e.to_string()))?;
    Ok(v.get(key).cloned().unwrap_or(Value::Null))
}

pub fn prefs_set(key: &str, value: Value, cx: &mut App) -> Result<Value, ErrorBody> {
    let mut applied = false;
    let keep = value.clone();
    prefs_store::update(cx, |p| {
        let Ok(mut v) = serde_json::to_value(&*p) else { return };
        let Some(obj) = v.as_object_mut() else { return };
        if !obj.contains_key(key) {
            return;
        }
        obj.insert(key.to_owned(), value);
        if let Ok(next) = serde_json::from_value(v) {
            *p = next;
            applied = true;
        }
    });
    if applied { Ok(keep) } else { Err(ErrorBody::bad_args(format!("cannot set pref {key}"))) }
}
