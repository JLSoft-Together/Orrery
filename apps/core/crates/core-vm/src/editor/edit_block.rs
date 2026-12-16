use serde::{Deserialize, Serialize};

pub const MAX_EDIT_BYTES: f64 = 2.0 * 1024.0 * 1024.0;
pub const MAX_EDIT_LINES: f64 = 50_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EditBlock {
    Large,
    Lines,
    Encoding,
    Kind,
    Unavailable,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ViewInfo {
    pub kind: String,
    pub size: f64,
    pub invalid_utf8: bool,
    pub mtime_ms: f64,
}

pub fn edit_block(view: Option<&ViewInfo>, line_count: f64, can_write: bool) -> Option<EditBlock> {
    if !can_write {
        return Some(EditBlock::Unavailable);
    }
    let v = match view {
        Some(v) if v.kind == "text" => v,
        _ => return Some(EditBlock::Kind),
    };
    if v.invalid_utf8 {
        return Some(EditBlock::Encoding);
    }
    if v.size > MAX_EDIT_BYTES {
        return Some(EditBlock::Large);
    }
    if line_count > MAX_EDIT_LINES {
        return Some(EditBlock::Lines);
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DiskChange {
    Ignore,
    Reload,
    Conflict,
}

pub fn disk_change_action(next: Option<&ViewInfo>, known_mtime: Option<f64>, dirty: bool) -> DiskChange {
    let Some(n) = next else { return DiskChange::Ignore };
    if n.kind == "text" && known_mtime.is_some_and(|k| (n.mtime_ms - k).abs() < 0.5) {
        return DiskChange::Ignore;
    }
    if dirty {
        DiskChange::Conflict
    } else {
        DiskChange::Reload
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct KeyInfo {
    pub code: String,
    pub key: String,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub alt_key: bool,
    pub shift_key: bool,
}

fn plain(e: &KeyInfo) -> bool {
    !e.ctrl_key && !e.meta_key && !e.alt_key && !e.shift_key
}

fn primary(e: &KeyInfo, mac: bool) -> bool {
    let m = if mac { e.meta_key && !e.ctrl_key } else { e.ctrl_key && !e.meta_key };
    m && !e.alt_key && !e.shift_key
}

pub fn is_edit_key(e: &KeyInfo) -> bool {
    plain(e) && (e.code == "KeyE" || e.key == "e" || e.key == "E")
}

pub fn is_save_key(e: &KeyInfo, mac: bool) -> bool {
    primary(e, mac) && e.code == "KeyS"
}

pub fn is_select_all_key(e: &KeyInfo, mac: bool) -> bool {
    primary(e, mac) && e.code == "KeyA"
}

pub fn editor_keeps_key(e: &KeyInfo, mac: bool) -> bool {
    if mac {
        return false;
    }
    e.alt_key && !e.ctrl_key && !e.meta_key && (e.code == "ArrowUp" || e.code == "ArrowDown")
}
