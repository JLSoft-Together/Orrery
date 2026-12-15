use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::agent_tools::prefs::PrefWrite;
use crate::collate::locale_compare;

pub const MERGE_STORAGE_KEY: &str = "ccm.deviceMerge";
pub const REMOTE_PACKAGE: &str = "dev.ccm.orrery.remote";
const MAX_CHOICES: usize = 200;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdbDevice {
    pub id: String,
    pub state: String,
    pub transport: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
    pub name: String,
    pub online: bool,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvdInfo {
    pub name: String,
    pub display_name: String,
    #[serde(default)]
    pub api: Option<i64>,
    #[serde(default)]
    pub abi: Option<String>,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteDevice {
    pub device_id: String,
    pub name: String,
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adb_serial_hash: Option<String>,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MergeChoices {
    #[serde(default)]
    pub merged: Vec<String>,
    #[serde(default)]
    pub split: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MergeSuggestion {
    pub key: String,
    pub remote_id: String,
    pub adb_id: String,
    pub remote_name: String,
    pub adb_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RowKind {
    Phone,
    Emulator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RowLink {
    Hash,
    Chosen,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceRow {
    pub key: String,
    pub kind: RowKind,
    pub name: String,
    pub model: String,
    pub remote: Option<RemoteDevice>,
    pub adb: Option<AdbDevice>,
    pub avd: Option<AvdInfo>,
    pub link: Option<RowLink>,
    pub suggestion: Option<MergeSuggestion>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeInput {
    pub remote: Vec<RemoteDevice>,
    pub adb: Vec<AdbDevice>,
    pub avds: Vec<AvdInfo>,
    pub hashes: BTreeMap<String, String>,
    pub choices: MergeChoices,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeResult {
    pub rows: Vec<DeviceRow>,
    pub suggestions: Vec<MergeSuggestion>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RowFilter {
    All,
    Remote,
    Adb,
    Emulator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilterCounts {
    pub all: usize,
    pub remote: usize,
    pub adb: usize,
    pub emulator: usize,
}

pub fn pair_key(remote_id: &str, adb_id: &str) -> String {
    format!("{remote_id}|{adb_id}")
}

fn squash(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect()
}

fn tokens(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
        .filter(|t| t.len() >= 3 && !matches!(*t, "android" | "phone" | "device"))
        .map(String::from)
        .collect()
}

pub fn same_model(a: Option<&str>, b: Option<&str>) -> bool {
    let x = squash(a.unwrap_or(""));
    let y = squash(b.unwrap_or(""));
    if x.len() < 4 || y.len() < 4 {
        return false;
    }
    x.contains(&y) || y.contains(&x)
}

pub fn close_names(a: &str, b: &str) -> bool {
    let x = squash(a);
    let y = squash(b);
    if x.len() >= 3 && y.len() >= 3 && (x.contains(&y) || y.contains(&x)) {
        return true;
    }
    let tb = tokens(b);
    tokens(a).iter().any(|p| tb.iter().any(|q| p == q || p.starts_with(q.as_str()) || q.starts_with(p.as_str())))
}

pub fn empty_choices() -> MergeChoices {
    MergeChoices::default()
}

pub fn parse_choices(raw: Option<&str>) -> MergeChoices {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else { return empty_choices() };
    let Ok(v) = serde_json::from_str::<Value>(raw) else { return empty_choices() };
    let list = |k: &str| -> Vec<String> {
        match v.get(k) {
            Some(Value::Array(a)) => a.iter().filter_map(|s| s.as_str().map(String::from)).take(MAX_CHOICES).collect(),
            _ => Vec::new(),
        }
    };
    MergeChoices { merged: list("merged"), split: list("split") }
}

pub fn choices_write(choices: &MergeChoices) -> PrefWrite {
    PrefWrite { key: MERGE_STORAGE_KEY.into(), value: serde_json::to_string(choices).ok() }
}

pub fn choose(choices: &MergeChoices, key: &str, merge: bool) -> MergeChoices {
    let (own, opposite) = if merge { (&choices.merged, &choices.split) } else { (&choices.split, &choices.merged) };
    let other: Vec<String> = opposite.iter().filter(|k| *k != key).cloned().collect();
    let mut same: Vec<String> = own.iter().filter(|k| *k != key).cloned().collect();
    same.push(key.to_string());
    if same.len() > MAX_CHOICES {
        same.drain(..same.len() - MAX_CHOICES);
    }
    if merge {
        MergeChoices { merged: same, split: other }
    } else {
        MergeChoices { merged: other, split: same }
    }
}

pub fn forget_choice(choices: &MergeChoices, key: &str) -> MergeChoices {
    MergeChoices { merged: choices.merged.iter().filter(|k| *k != key).cloned().collect(), split: choices.split.iter().filter(|k| *k != key).cloned().collect() }
}

pub fn is_online_row(row: &DeviceRow) -> bool {
    row.remote.as_ref().is_some_and(|r| r.state == "connected") || row.adb.as_ref().is_some_and(|a| a.online && a.state == "ready")
}

fn join_known(parts: [Option<String>; 2]) -> String {
    parts.into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
}

fn model_line(remote: Option<&RemoteDevice>, adb: Option<&AdbDevice>, avd: Option<&AvdInfo>) -> String {
    if let Some(r) = remote.filter(|r| r.model.as_deref().is_some_and(|m| !m.is_empty())) {
        return join_known([r.model.clone(), r.os.clone()]);
    }
    if let Some(a) = avd {
        let api = a.api.filter(|n| *n != 0).map(|n| format!("API {n}"));
        return join_known([Some(a.device.clone().unwrap_or_else(|| a.display_name.clone())), api]);
    }
    let from_adb = adb.and_then(|a| a.model.clone().or_else(|| a.product.clone()));
    from_adb.or_else(|| remote.and_then(|r| r.os.clone())).unwrap_or_default()
}

fn is_emulator(a: &AdbDevice) -> bool {
    a.transport == "emulator"
}

struct Match<'a> {
    adb: &'a AdbDevice,
    link: RowLink,
}

pub fn merge_devices(input: &MergeInput) -> MergeResult {
    let remotes: Vec<&RemoteDevice> = input.remote.iter().filter(|d| d.state != "revoked").collect();
    let mut avd_by_serial: BTreeMap<&str, &AvdInfo> = BTreeMap::new();
    for a in &input.avds {
        if let Some(s) = a.serial.as_deref().filter(|s| !s.is_empty()) {
            avd_by_serial.insert(s, a);
        }
    }
    let mut used_adb: BTreeSet<&str> = BTreeSet::new();
    let mut rows: Vec<DeviceRow> = Vec::new();
    let mut suggestions: Vec<MergeSuggestion> = Vec::new();
    let mut suggested_adb: BTreeSet<&str> = BTreeSet::new();

    let mut made: Vec<(&RemoteDevice, Option<Match>)> = Vec::new();
    for remote in remotes {
        let hash = remote.adb_serial_hash.as_deref().map(str::to_lowercase).filter(|h| !h.is_empty());
        let by_hash = hash.and_then(|h| input.adb.iter().find(|a| !used_adb.contains(a.id.as_str()) && input.hashes.get(&a.id).is_some_and(|x| *x == h)));
        let found = match by_hash {
            Some(adb) => Some(Match { adb, link: RowLink::Hash }),
            None => input
                .adb
                .iter()
                .find(|a| !used_adb.contains(a.id.as_str()) && input.choices.merged.contains(&pair_key(&remote.device_id, &a.id)))
                .map(|adb| Match { adb, link: RowLink::Chosen }),
        };
        if let Some(m) = &found {
            used_adb.insert(m.adb.id.as_str());
        }
        made.push((remote, found));
    }

    for (remote, found) in &made {
        let mut suggestion: Option<MergeSuggestion> = None;
        if found.is_none() {
            let candidate = input.adb.iter().find(|a| {
                !is_emulator(a)
                    && !used_adb.contains(a.id.as_str())
                    && !suggested_adb.contains(a.id.as_str())
                    && !input.choices.split.contains(&pair_key(&remote.device_id, &a.id))
                    && same_model(remote.model.as_deref(), a.model.as_deref())
                    && close_names(&remote.name, &a.name)
            });
            if let Some(c) = candidate {
                let s = MergeSuggestion { key: pair_key(&remote.device_id, &c.id), remote_id: remote.device_id.clone(), adb_id: c.id.clone(), remote_name: remote.name.clone(), adb_name: c.name.clone() };
                suggestions.push(s.clone());
                suggested_adb.insert(c.id.as_str());
                suggestion = Some(s);
            }
        }
        let adb = found.as_ref().map(|m| m.adb);
        let avd = adb.and_then(|a| avd_by_serial.get(a.id.as_str()).copied());
        rows.push(DeviceRow {
            key: avd.map_or_else(|| format!("r:{}", remote.device_id), |v| format!("v:{}", v.name)),
            kind: if adb.is_some_and(is_emulator) { RowKind::Emulator } else { RowKind::Phone },
            name: remote.name.clone(),
            model: model_line(Some(remote), adb, avd),
            remote: Some((*remote).clone()),
            adb: adb.cloned(),
            avd: avd.cloned(),
            link: found.as_ref().map(|m| m.link),
            suggestion,
        });
    }

    let mut taken: BTreeSet<String> = rows.iter().map(|r| r.key.clone()).collect();
    for adb in &input.adb {
        if used_adb.contains(adb.id.as_str()) {
            continue;
        }
        let avd = avd_by_serial.get(adb.id.as_str()).copied();
        let key = avd.map_or_else(|| format!("a:{}", adb.id), |v| format!("v:{}", v.name));
        if !taken.insert(key.clone()) {
            continue;
        }
        rows.push(DeviceRow {
            key,
            kind: if is_emulator(adb) { RowKind::Emulator } else { RowKind::Phone },
            name: avd.map_or_else(|| adb.name.clone(), |v| v.display_name.clone()),
            model: model_line(None, Some(adb), avd),
            remote: None,
            adb: Some(adb.clone()),
            avd: avd.cloned(),
            link: None,
            suggestion: None,
        });
    }

    for avd in &input.avds {
        let key = format!("v:{}", avd.name);
        if taken.contains(&key) || avd.serial.as_deref().is_some_and(|s| !s.is_empty()) {
            continue;
        }
        taken.insert(key.clone());
        rows.push(DeviceRow { key, kind: RowKind::Emulator, name: avd.display_name.clone(), model: model_line(None, None, Some(avd)), remote: None, adb: None, avd: Some(avd.clone()), link: None, suggestion: None });
    }

    rows.sort_by(|a, b| is_online_row(b).cmp(&is_online_row(a)).then_with(|| locale_compare(&a.name, &b.name)));
    MergeResult { rows, suggestions }
}

pub fn matches_filter(row: &DeviceRow, filter: RowFilter) -> bool {
    match filter {
        RowFilter::Remote => row.remote.is_some(),
        RowFilter::Adb => row.adb.is_some() && row.kind == RowKind::Phone,
        RowFilter::Emulator => row.kind == RowKind::Emulator,
        RowFilter::All => true,
    }
}

pub fn count_filters(rows: &[DeviceRow]) -> FilterCounts {
    let n = |f: RowFilter| rows.iter().filter(|r| matches_filter(r, f)).count();
    FilterCounts { all: rows.len(), remote: n(RowFilter::Remote), adb: n(RowFilter::Adb), emulator: n(RowFilter::Emulator) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn choices_roundtrip_and_cap() {
        let mut c = empty_choices();
        for i in 0..210 {
            c = choose(&c, &format!("k{i}"), true);
        }
        assert_eq!(c.merged.len(), 200);
        assert_eq!(c.merged.last().map(String::as_str), Some("k209"));
        let w = choices_write(&choose(&empty_choices(), "a|b", true));
        assert_eq!(w.key, "ccm.deviceMerge");
        assert_eq!(w.value.as_deref(), Some(r#"{"merged":["a|b"],"split":[]}"#));
        assert_eq!(parse_choices(Some(r#"{"merged":[1,"x"],"split":"y"}"#)), MergeChoices { merged: vec!["x".into()], split: vec![] });
        assert_eq!(parse_choices(Some("{nope")), empty_choices());
        assert_eq!(parse_choices(None), empty_choices());
    }

    #[test]
    fn merges_by_hash_case_insensitive() {
        let input: MergeInput = serde_json::from_value(json!({
            "remote": [{ "deviceId": "r1", "name": "Galaxy A33", "state": "connected", "model": "SM-A336E", "adbSerialHash": "ABCDEF" }],
            "adb": [{ "id": "R58M", "state": "ready", "transport": "usb", "model": "SM_A336E", "product": null, "device": null, "transportId": null, "alias": null, "name": "SM_A336E", "online": true, "lastSeen": null }],
            "avds": [],
            "hashes": { "R58M": "abcdef" },
            "choices": { "merged": [], "split": [] }
        }))
        .unwrap();
        let out = merge_devices(&input);
        assert_eq!(out.rows.len(), 1);
        assert_eq!(out.rows[0].link, Some(RowLink::Hash));
        assert_eq!(out.rows[0].model, "SM-A336E");
        let back = serde_json::to_value(&out.rows[0].adb).unwrap();
        assert_eq!(back["lastSeen"], Value::Null);
    }
}
