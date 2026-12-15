use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::model::DevPkgVersion;
use crate::js::js_trim;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RowAction {
    Update,
    Install,
    Boot,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RowKind {
    Phone,
    Emulator,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RowRemote {
    #[serde(default)]
    pub revoking: Option<bool>,
    #[serde(default)]
    pub app_version: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RowAdb {
    pub id: String,
    pub online: bool,
    pub state: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RowAvd {
    #[serde(default)]
    pub abi: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DeviceRow {
    pub kind: RowKind,
    #[serde(default)]
    pub remote: Option<RowRemote>,
    #[serde(default)]
    pub adb: Option<RowAdb>,
    #[serde(default)]
    pub avd: Option<RowAvd>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionContext {
    pub desktop_version: String,
    pub pkg: BTreeMap<String, Option<DevPkgVersion>>,
    pub can_install: bool,
}

fn parse(v: &str) -> Option<Vec<f64>> {
    let t = js_trim(v);
    let t = t.strip_prefix('v').unwrap_or(t);
    let bytes = t.as_bytes();
    let mut i = 0;
    let digits = |from: usize| bytes[from..].iter().take_while(|b| b.is_ascii_digit()).count();
    let first = digits(0);
    if first == 0 {
        return None;
    }
    i += first;
    while bytes.get(i) == Some(&b'.') {
        let n = digits(i + 1);
        if n == 0 {
            break;
        }
        i += 1 + n;
    }
    Some(t[..i].split('.').map(|p| p.parse::<f64>().unwrap_or(0.0)).collect())
}

pub fn compare_versions(a: &str, b: &str) -> Option<i32> {
    let x = parse(a)?;
    let y = parse(b)?;
    for i in 0..x.len().max(y.len()) {
        let d = x.get(i).copied().unwrap_or(0.0) - y.get(i).copied().unwrap_or(0.0);
        if d != 0.0 {
            return Some(if d < 0.0 { -1 } else { 1 });
        }
    }
    Some(0)
}

pub fn is_older(version: &str, than: &str) -> bool {
    compare_versions(version, than) == Some(-1)
}

pub fn is_x86_emulator(row: &DeviceRow) -> bool {
    row.avd.as_ref().and_then(|a| a.abi.as_deref()).is_some_and(|abi| abi.to_ascii_lowercase().contains("x86"))
}

pub fn installed_version(row: &DeviceRow, pkg: Option<&DevPkgVersion>) -> String {
    if let Some(DevPkgVersion::Installed { version_name, .. }) = pkg {
        return version_name.clone();
    }
    row.remote.as_ref().and_then(|r| r.app_version.clone()).unwrap_or_default()
}

pub fn row_action(row: &DeviceRow, ctx: &ActionContext) -> Option<RowAction> {
    if row.remote.as_ref().and_then(|r| r.revoking).unwrap_or(false) {
        return None;
    }
    if row.avd.is_some() && row.adb.is_none() {
        return Some(RowAction::Boot);
    }
    let adb = row.adb.as_ref()?;
    if !adb.online || adb.state != "ready" || !ctx.can_install {
        return None;
    }
    let pkg = ctx.pkg.get(&adb.id).and_then(Option::as_ref)?;
    match pkg {
        DevPkgVersion::Failed(_) => None,
        DevPkgVersion::NotInstalled => Some(if row.kind == RowKind::Emulator && is_x86_emulator(row) { RowAction::Blocked } else { RowAction::Install }),
        DevPkgVersion::Installed { .. } => {
            let current = installed_version(row, Some(pkg));
            (!current.is_empty() && !ctx.desktop_version.is_empty() && is_older(&current, &ctx.desktop_version)).then_some(RowAction::Update)
        }
    }
}
