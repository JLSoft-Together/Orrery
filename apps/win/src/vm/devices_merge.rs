use super::devices::{AdbDevice, AvdInfo, RemoteDevice};
pub use super::devices::{MergeChoices, choose, forget_choice, pair_key, parse_choices};
use std::collections::{BTreeMap, HashMap, HashSet};

fn squash(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect()
}

fn tokens(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
        .filter(|t| t.len() >= 3 && !matches!(*t, "android" | "phone" | "device"))
        .map(str::to_owned)
        .collect()
}

pub fn same_model(a: Option<&str>, b: Option<&str>) -> bool {
    let (x, y) = (squash(a.unwrap_or("")), squash(b.unwrap_or("")));
    x.len() >= 4 && y.len() >= 4 && (x.contains(&y) || y.contains(&x))
}

pub fn close_names(a: &str, b: &str) -> bool {
    let (x, y) = (squash(a), squash(b));
    if x.len() >= 3 && y.len() >= 3 && (x.contains(&y) || y.contains(&x)) {
        return true;
    }
    let tb = tokens(b);
    tokens(a).iter().any(|p| tb.iter().any(|q| p.starts_with(q.as_str()) || q.starts_with(p.as_str())))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Phone,
    Emulator,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Hash,
    Chosen,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MergeSuggestion {
    pub key: String,
    pub remote_id: String,
    pub adb_id: String,
    pub remote_name: String,
    pub adb_name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceRow {
    pub key: String,
    pub kind: RowKind,
    pub name: String,
    pub model: String,
    pub remote: Option<RemoteDevice>,
    pub adb: Option<AdbDevice>,
    pub avd: Option<AvdInfo>,
    pub link: Option<Link>,
    pub suggestion: Option<MergeSuggestion>,
}

#[derive(Clone, Debug, Default)]
pub struct MergeInput {
    pub remote: Vec<RemoteDevice>,
    pub adb: Vec<AdbDevice>,
    pub avds: Vec<AvdInfo>,
    pub hashes: HashMap<String, String>,
    pub choices: MergeChoices,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MergeResult {
    pub rows: Vec<DeviceRow>,
    pub suggestions: Vec<MergeSuggestion>,
}

impl DeviceRow {
    pub fn is_online(&self) -> bool {
        self.remote.as_ref().is_some_and(|r| r.state == "connected") || self.adb.as_ref().is_some_and(|a| a.online && a.state == "ready")
    }
}

fn non_empty(s: &Option<String>) -> Option<&str> {
    s.as_deref().filter(|s| !s.is_empty())
}

fn model_line(remote: Option<&RemoteDevice>, adb: Option<&AdbDevice>, avd: Option<&AvdInfo>) -> String {
    if let Some(m) = remote.and_then(|r| non_empty(&r.model)) {
        return [Some(m), remote.and_then(|r| non_empty(&r.os))].into_iter().flatten().collect::<Vec<_>>().join(", ");
    }
    if let Some(a) = avd {
        let dev = a.device.as_deref().unwrap_or(&a.display_name);
        let api = a.api.filter(|n| *n != 0).map(|n| format!("API {n}"));
        return [Some(dev.to_owned()), api].into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
    }
    adb.and_then(|a| a.model.as_deref().or(a.product.as_deref())).or(remote.and_then(|r| r.os.as_deref())).unwrap_or("").to_owned()
}

fn kind_of(adb: Option<&AdbDevice>) -> RowKind {
    if adb.is_some_and(|a| a.transport == "emulator") { RowKind::Emulator } else { RowKind::Phone }
}

pub fn merge_devices(input: &MergeInput) -> MergeResult {
    let avd_by_serial: HashMap<&str, &AvdInfo> = input.avds.iter().filter_map(|a| a.serial.as_deref().map(|s| (s, a))).collect();
    let mut used: HashSet<&str> = HashSet::new();
    let mut suggested: HashSet<&str> = HashSet::new();
    let mut rows = Vec::new();
    let mut suggestions = Vec::new();
    let mut made: Vec<(&RemoteDevice, Option<(&AdbDevice, Link)>)> = Vec::new();
    for r in input.remote.iter().filter(|r| r.state != "revoked") {
        let by_hash =
            non_empty(&r.adb_serial_hash).map(str::to_lowercase).and_then(|h| input.adb.iter().find(|a| !used.contains(a.id.as_str()) && input.hashes.get(&a.id) == Some(&h)));
        let m = by_hash
            .map(|a| (a, Link::Hash))
            .or_else(|| input.adb.iter().find(|a| !used.contains(a.id.as_str()) && input.choices.merged.contains(&pair_key(&r.device_id, &a.id))).map(|a| (a, Link::Chosen)));
        if let Some((a, _)) = m {
            used.insert(a.id.as_str());
        }
        made.push((r, m));
    }
    for (remote, m) in made {
        let mut suggestion = None;
        if m.is_none() {
            let cand = input.adb.iter().find(|a| {
                a.transport != "emulator"
                    && !used.contains(a.id.as_str())
                    && !suggested.contains(a.id.as_str())
                    && !input.choices.split.contains(&pair_key(&remote.device_id, &a.id))
                    && same_model(remote.model.as_deref(), a.model.as_deref())
                    && close_names(&remote.name, &a.name)
            });
            if let Some(a) = cand {
                let s = MergeSuggestion {
                    key: pair_key(&remote.device_id, &a.id),
                    remote_id: remote.device_id.clone(),
                    adb_id: a.id.clone(),
                    remote_name: remote.name.clone(),
                    adb_name: a.name.clone(),
                };
                suggestions.push(s.clone());
                suggested.insert(a.id.as_str());
                suggestion = Some(s);
            }
        }
        let adb = m.map(|(a, _)| a);
        let avd = adb.and_then(|a| avd_by_serial.get(a.id.as_str()).copied());
        rows.push(DeviceRow {
            key: avd.map_or_else(|| format!("r:{}", remote.device_id), |v| format!("v:{}", v.name)),
            kind: kind_of(adb),
            name: remote.name.clone(),
            model: model_line(Some(remote), adb, avd),
            remote: Some(remote.clone()),
            adb: adb.cloned(),
            avd: avd.cloned(),
            link: m.map(|(_, l)| l),
            suggestion,
        });
    }
    let mut taken: HashSet<String> = rows.iter().map(|r| r.key.clone()).collect();
    for a in input.adb.iter().filter(|a| !used.contains(a.id.as_str())) {
        let avd = avd_by_serial.get(a.id.as_str()).copied();
        let key = avd.map_or_else(|| format!("a:{}", a.id), |v| format!("v:{}", v.name));
        if !taken.insert(key.clone()) {
            continue;
        }
        let name = avd.map_or_else(|| a.name.clone(), |v| v.display_name.clone());
        rows.push(DeviceRow {
            key,
            kind: kind_of(Some(a)),
            name,
            model: model_line(None, Some(a), avd),
            remote: None,
            adb: Some(a.clone()),
            avd: avd.cloned(),
            link: None,
            suggestion: None,
        });
    }
    for v in input.avds.iter().filter(|v| v.serial.is_none()) {
        let key = format!("v:{}", v.name);
        if taken.insert(key.clone()) {
            rows.push(DeviceRow {
                key,
                kind: RowKind::Emulator,
                name: v.display_name.clone(),
                model: model_line(None, None, Some(v)),
                remote: None,
                adb: None,
                avd: Some(v.clone()),
                link: None,
                suggestion: None,
            });
        }
    }
    rows.sort_by(|a, b| b.is_online().cmp(&a.is_online()).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())).then_with(|| a.name.cmp(&b.name)));
    MergeResult { rows, suggestions }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowFilter {
    All,
    Remote,
    Adb,
    Emulator,
}

pub fn matches_filter(row: &DeviceRow, f: RowFilter) -> bool {
    match f {
        RowFilter::Remote => row.remote.is_some(),
        RowFilter::Adb => row.adb.is_some() && row.kind == RowKind::Phone,
        RowFilter::Emulator => row.kind == RowKind::Emulator,
        RowFilter::All => true,
    }
}

pub fn count_filters(rows: &[DeviceRow]) -> BTreeMap<&'static str, usize> {
    let n = |f| rows.iter().filter(|r| matches_filter(r, f)).count();
    BTreeMap::from([("all", rows.len()), ("remote", n(RowFilter::Remote)), ("adb", n(RowFilter::Adb)), ("emulator", n(RowFilter::Emulator))])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn remote(id: &str, name: &str) -> RemoteDevice {
        RemoteDevice { device_id: id.into(), name: name.into(), state: "connected".into(), model: Some("SM-A336E".into()), ..Default::default() }
    }

    fn adb(id: &str, name: &str) -> AdbDevice {
        AdbDevice { id: id.into(), state: "ready".into(), transport: "usb".into(), model: Some("SM_A336E".into()), name: name.into(), online: true, ..Default::default() }
    }

    fn avd(serial: Option<&str>) -> AvdInfo {
        AvdInfo {
            name: "Medium_Phone_API_35".into(),
            display_name: "Medium Phone API 35".into(),
            api: Some(35),
            device: Some("pixel_7".into()),
            serial: serial.map(str::to_owned),
            ..Default::default()
        }
    }

    fn base() -> MergeInput {
        MergeInput::default()
    }

    #[test]
    fn merges_same_serial_hash_into_one_row_ignoring_case() {
        let mut i = base();
        i.remote = vec![RemoteDevice { adb_serial_hash: Some("ABCDEF0123456789".into()), ..remote("r1", "Galaxy A33") }];
        i.adb = vec![adb("R58M", "SM_A336E")];
        i.hashes.insert("R58M".into(), "abcdef0123456789".into());
        let out = merge_devices(&i);
        assert_eq!(out.rows.len(), 1);
        assert_eq!((out.rows[0].kind, out.rows[0].link), (RowKind::Phone, Some(Link::Hash)));
        assert!(out.suggestions.is_empty());
    }

    #[test]
    fn suggests_for_same_model_with_close_name_and_keeps_two_rows() {
        let mut i = base();
        i.remote = vec![remote("r1", "Galaxy A33")];
        i.adb = vec![adb("R58M", "A33 work phone")];
        let out = merge_devices(&i);
        assert_eq!(out.rows.len(), 2);
        assert_eq!(
            out.suggestions,
            vec![MergeSuggestion {
                key: pair_key("r1", "R58M"),
                remote_id: "r1".into(),
                adb_id: "R58M".into(),
                remote_name: "Galaxy A33".into(),
                adb_name: "A33 work phone".into()
            }]
        );
        i.remote.push(remote("r2", "Galaxy A33 spare"));
        let out = merge_devices(&i);
        assert_eq!(out.suggestions.len(), 1);
        assert_eq!(out.rows.iter().filter(|r| r.suggestion.is_some()).count(), 1);
    }

    #[test]
    fn never_merges_by_name_or_model_alone() {
        let mut i = base();
        i.remote = vec![RemoteDevice { model: Some("Pixel 8".into()), ..remote("r1", "Pixel 8") }];
        i.adb = vec![AdbDevice { model: Some("Redmi Note 12".into()), ..adb("R58M", "Pixel 8") }];
        let out = merge_devices(&i);
        assert_eq!((out.rows.len(), out.suggestions.len()), (2, 0));
        i.remote = vec![remote("r1", "Kitchen tablet")];
        i.adb = vec![adb("R58M", "Desk unit")];
        let out = merge_devices(&i);
        assert_eq!((out.rows.len(), out.suggestions.len()), (2, 0));
    }

    #[test]
    fn remembers_merge_and_keep_apart() {
        let mut i = base();
        i.remote = vec![remote("r1", "Galaxy A33")];
        i.adb = vec![adb("R58M", "A33 work phone")];
        let k = pair_key("r1", "R58M");
        i.choices = choose(&MergeChoices::default(), &k, true);
        let out = merge_devices(&i);
        assert_eq!((out.rows.len(), out.rows[0].link), (1, Some(Link::Chosen)));
        i.choices = choose(&MergeChoices::default(), &k, false);
        let out = merge_devices(&i);
        assert_eq!((out.rows.len(), out.suggestions.len()), (2, 0));
    }

    #[test]
    fn choice_replaces_opposite_and_can_be_forgotten() {
        let k = pair_key("r1", "R58M");
        let both = choose(&choose(&MergeChoices::default(), &k, true), &k, false);
        assert_eq!(both, MergeChoices { merged: vec![], split: vec![k.clone()] });
        assert_eq!(forget_choice(&both, &k), MergeChoices::default());
        assert_eq!(parse_choices("{nope"), MergeChoices::default());
        assert_eq!(parse_choices(r#"{"merged":[1,"x"],"split":"y"}"#), MergeChoices { merged: vec!["x".into()], split: vec![] });
    }

    #[test]
    fn one_adb_device_is_claimed_by_one_remote_only() {
        let mut i = base();
        let hashed = |id: &str| RemoteDevice { adb_serial_hash: Some("aa".into()), ..remote(id, id) };
        i.remote = vec![hashed("r1"), hashed("r2")];
        i.adb = vec![adb("R58M", "SM_A336E")];
        i.hashes.insert("R58M".into(), "aa".into());
        let out = merge_devices(&i);
        assert_eq!((out.rows.iter().filter(|r| r.adb.is_some()).count(), out.rows.len()), (1, 2));
    }

    #[test]
    fn drops_revoked_remotes() {
        let mut i = base();
        i.remote = vec![RemoteDevice { state: "revoked".into(), ..remote("x", "x") }, RemoteDevice { revoking: true, ..remote("y", "y") }];
        let ids: Vec<_> = merge_devices(&i).rows.iter().filter_map(|r| r.remote.as_ref().map(|r| r.device_id.clone())).collect();
        assert_eq!(ids, vec!["y"]);
    }

    #[test]
    fn lists_offline_avd_and_running_emulator_once() {
        let mut i = base();
        i.avds = vec![avd(None)];
        let off = merge_devices(&i);
        assert_eq!((off.rows.len(), off.rows[0].kind, off.rows[0].name.as_str(), off.rows[0].adb.is_none()), (1, RowKind::Emulator, "Medium Phone API 35", true));
        assert_eq!(off.rows[0].model, "pixel_7, API 35");
        i.avds = vec![avd(Some("emulator-5554"))];
        i.adb = vec![AdbDevice { transport: "emulator".into(), ..adb("emulator-5554", "sdk_gphone") }];
        let on = merge_devices(&i);
        assert_eq!((on.rows.len(), on.rows[0].key.as_str(), on.rows[0].kind), (1, "v:Medium_Phone_API_35", RowKind::Emulator));
    }

    #[test]
    fn no_suggestion_into_emulator_and_online_rows_sort_first() {
        let mut i = base();
        i.remote = vec![RemoteDevice { model: Some("sdk_gphone".into()), ..remote("r1", "sdk gphone") }];
        i.adb = vec![AdbDevice { transport: "emulator".into(), model: Some("sdk_gphone".into()), ..adb("emulator-5554", "sdk gphone") }];
        assert!(merge_devices(&i).suggestions.is_empty());
        let st = |id: &str, name: &str, state: &str| RemoteDevice { state: state.into(), model: None, ..remote(id, name) };
        i.adb.clear();
        i.remote = vec![st("z", "Zed", "connected"), st("a", "Alpha", "idle"), st("m", "Mid", "connected")];
        let names: Vec<_> = merge_devices(&i).rows.iter().map(|r| r.name.clone()).collect();
        assert_eq!(names, vec!["Mid", "Zed", "Alpha"]);
    }

    #[test]
    fn filters_and_counts_by_role() {
        let mut i = base();
        i.remote = vec![RemoteDevice { adb_serial_hash: Some("aa".into()), ..remote("r1", "Galaxy A33") }];
        i.adb = vec![adb("R58M", "SM_A336E"), AdbDevice { transport: "wifi".into(), model: Some("X".into()), ..adb("WIFI", "X") }];
        i.hashes.insert("R58M".into(), "aa".into());
        i.avds = vec![avd(None)];
        let rows = merge_devices(&i).rows;
        let c = count_filters(&rows);
        assert_eq!((c["all"], c["remote"], c["adb"], c["emulator"]), (3, 1, 2, 1));
    }

    #[test]
    fn similarity_helpers() {
        assert!(same_model(Some("Samsung SM-A336E"), Some("SM_A336E")));
        assert!(!same_model(Some("A33"), Some("A33")));
        assert!(!same_model(None, Some("SM_A336E")));
        assert!(close_names("Galaxy A33", "A33 work phone"));
        assert!(close_names("SM-A336E", "sm_a336e"));
        assert!(!close_names("Kitchen tablet", "Desk unit"));
    }
}
