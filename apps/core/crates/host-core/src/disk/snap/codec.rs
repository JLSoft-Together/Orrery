use super::*;

pub(super) fn size(v: &Value) -> u64 {
    v.as_f64().filter(|n| n.is_finite() && *n >= 0.0).map_or(0, |n| n.floor() as u64)
}

pub(super) fn path_text(v: &Value) -> Option<String> {
    v.as_str().filter(|s| !s.is_empty() && s.chars().count() <= PATH_MAX && !s.contains('\0')).map(str::to_owned)
}

pub fn clean_roots(raw: &Value) -> Vec<Root> {
    let mut left = DIRS_MAX;
    let mut out = Vec::new();
    for r in raw.as_array().into_iter().flatten().take(ROOTS_MAX) {
        let Some(p) = path_text(&r["path"]) else { continue };
        let mut dirs = Vec::new();
        for d in r["dirs"].as_array().into_iter().flatten() {
            if left == 0 {
                break;
            }
            let Some(pair) = d.as_array() else { continue };
            let Some(dp) = pair.first().and_then(path_text) else { continue };
            dirs.push((dp, pair.get(1).map_or(0, size)));
            left -= 1;
        }
        out.push(Root { path: p, size: size(&r["size"]), dirs });
    }
    out
}

pub fn clean_volumes(raw: &Value) -> Vec<Value> {
    raw.as_array()
        .into_iter()
        .flatten()
        .take(VOLUMES_MAX)
        .filter_map(|v| {
            let mount = path_text(&v["mount"])?;
            let label: String = v["label"].as_str().unwrap_or("").chars().take(120).collect();
            Some(json!({ "mount": mount, "label": label, "free": size(&v["free"]), "total": size(&v["total"]) }))
        })
        .collect()
}

pub fn to_snapshot(summary: &Value, volumes: &Value, at: u64) -> Option<Snapshot> {
    let roots = clean_roots(&summary["roots"]);
    (!roots.is_empty()).then(|| Snapshot { at, roots, volumes: clean_volumes(volumes) })
}

pub fn parse_snapshot(raw: &Value) -> Option<Snapshot> {
    if raw["v"] != json!(1) {
        return None;
    }
    let at = raw["at"].as_f64().filter(|n| n.is_finite() && *n > 0.0)?.floor() as u64;
    let roots = clean_roots(&raw["roots"]);
    (!roots.is_empty()).then(|| Snapshot { at, roots, volumes: clean_volumes(&raw["volumes"]) })
}

pub(super) fn snap_json(s: &Snapshot) -> Value {
    let roots: Vec<Value> = s.roots.iter().map(|r| json!({ "path": r.path, "size": r.size, "dirs": r.dirs.iter().map(|(p, n)| json!([p, n])).collect::<Vec<_>>() })).collect();
    json!({ "v": 1, "at": s.at, "roots": roots, "volumes": s.volumes })
}

pub(super) fn bytes_of(s: &Snapshot) -> u64 {
    s.roots.iter().map(|r| r.size).sum()
}

pub(super) fn meta_of(id: &str, s: &Snapshot) -> Value {
    json!({ "id": id, "at": s.at, "bytes": bytes_of(s), "roots": s.roots.iter().map(|r| r.path.clone()).collect::<Vec<_>>() })
}

pub fn is_snapshot_id(v: &str) -> bool {
    let Some((seq, at)) = v.split_once('-') else { return false };
    seq.len() == 8 && seq.bytes().all(|b| b.is_ascii_digit()) && (10..=15).contains(&at.len()) && at.bytes().all(|b| b.is_ascii_digit())
}

pub(super) fn file_seq(name: &str) -> Option<u64> {
    let id = name.strip_suffix(".json.gz")?;
    is_snapshot_id(id).then(|| id[..8].parse().ok()).flatten()
}
