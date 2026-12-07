use super::*;
use crate::persist::forecast::LimitSample;
use crate::persist::json_file::temp_dir;
use serde_json::json;
use std::fs;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

const Z: Zone = Zone::Fixed(0);
const R: &str = "2027-01-15T12:00:00.000Z";

fn limits(updated: &str, used: f64, resets: &str) -> PlanLimits {
    serde_json::from_value(json!({ "updatedAt": updated, "fiveHour": { "usedPct": used, "resetsAt": resets } })).unwrap()
}

fn homes(entries: &[(&str, PlanLimits)], top: &PlanLimits) -> PlanLimits {
    let mut out = top.clone();
    out.by_home = Some(entries.iter().map(|(k, l)| (k.to_string(), l.clone())).collect());
    out
}

fn rig(file: Option<PathBuf>) -> LimitHistory {
    let t = Arc::new(AtomicI64::new(1_800_000_000_000));
    LimitHistory::with_clock(file, Z, Box::new(move || t.load(Ordering::SeqCst))).with_system_key("sys")
}

fn samples(points: &[(f64, f64)]) -> Vec<LimitSample> {
    points.iter().map(|&(at, pct)| LimitSample { at, pct }).collect()
}

fn five<'a>(h: &'a LimitHistory, home: &str) -> &'a super::WindowState {
    &h.homes[home].windows[0]
}

#[test]
fn apply_records_once_per_report_thins_samples_and_resets_on_drop() {
    let mut h = rig(None);
    assert_eq!(h.apply(None), None);
    let first = h.apply(Some(&limits("2027-01-15T08:00:00.000Z", 10.0, R))).unwrap();
    assert_eq!(first.five_hour.as_ref().unwrap().forecast, None);
    h.apply(Some(&limits("2027-01-15T08:00:00.000Z", 50.0, R)));
    assert_eq!(five(&h, "sys").samples.len(), 1);
    h.apply(Some(&limits("2027-01-15T08:00:30.000Z", 11.0, R)));
    assert_eq!(five(&h, "sys").samples, samples(&[(1_800_000_000_000.0, 11.0)]));
    h.apply(Some(&limits("2027-01-15T08:15:00.000Z", 21.0, R)));
    let out = h.apply(Some(&limits("2027-01-15T08:30:00.000Z", 31.0, R))).unwrap();
    assert_eq!(out.five_hour.unwrap().forecast.unwrap().pct_per_hour, JsNum(40.0));
    h.apply(Some(&limits("2027-01-15T08:45:00.000Z", 5.0, R)));
    assert_eq!(five(&h, "sys").samples.len(), 1);
    h.apply(Some(&limits("2027-01-15T09:00:00.000Z", 6.0, "2027-01-15T18:00:00.000Z")));
    assert_eq!(five(&h, "sys").samples.len(), 1);
    assert_eq!(five(&h, "sys").resets_at.as_deref(), Some("2027-01-15T18:00:00.000Z"));
    let bad = h.apply(Some(&limits("soon", 1.0, R))).unwrap();
    assert_eq!(bad.updated_at, "soon");
    assert_eq!(five(&h, "sys").samples.len(), 1);
}

#[test]
fn forecast_runs_separately_for_each_home() {
    let mut h = rig(None);
    let reports = [("08:00", 10.0, 50.0), ("08:15", 20.0, 50.0), ("08:30", 30.0, 50.0)];
    let mut last = None;
    for (t, a, b) in reports {
        let at = format!("2027-01-15T{t}:00.000Z");
        let la = limits(&at, a, R);
        let lb = limits(&at, b, R);
        last = h.apply(Some(&homes(&[("sys", la.clone()), ("other", lb)], &la)));
    }
    let out = last.unwrap();
    let by = out.by_home.as_ref().unwrap();
    assert_eq!(by["sys"].five_hour.as_ref().unwrap().forecast.as_ref().unwrap().pct_per_hour, JsNum(40.0));
    let other = by["other"].five_hour.as_ref().unwrap().forecast.as_ref().unwrap();
    assert_eq!(other.pct_per_hour, JsNum(0.0));
    assert_eq!(out.five_hour.as_ref().unwrap().forecast.as_ref().unwrap().pct_per_hour, JsNum(40.0));
    assert!(by["sys"].by_home.is_none());
}

#[test]
fn top_level_falls_back_to_the_newest_home_without_system() {
    let mut h = rig(None);
    let a = limits("2027-01-15T08:00:00.000Z", 10.0, R);
    let b = limits("2027-01-15T09:00:00.000Z", 70.0, R);
    let out = h.apply(Some(&homes(&[("a", a), ("b", b.clone())], &b))).unwrap();
    assert_eq!(out.five_hour.unwrap().used_pct, JsNum(70.0));
    assert_eq!(out.by_home.unwrap().len(), 2);
}

#[test]
fn reset_moving_in_one_home_leaves_the_other_alone() {
    let mut h = rig(None);
    let a1 = limits("2027-01-15T08:00:00.000Z", 10.0, R);
    let b1 = limits("2027-01-15T08:00:00.000Z", 10.0, R);
    h.apply(Some(&homes(&[("a", a1.clone()), ("b", b1)], &a1)));
    let a2 = limits("2027-01-15T08:15:00.000Z", 20.0, "2027-01-15T18:00:00.000Z");
    let b2 = limits("2027-01-15T08:15:00.000Z", 20.0, R);
    h.apply(Some(&homes(&[("a", a2.clone()), ("b", b2)], &a2)));
    assert_eq!(five(&h, "a").samples.len(), 1);
    assert_eq!(five(&h, "b").samples.len(), 2);
}

#[test]
fn saves_v2_and_reloads() {
    let dir = temp_dir("limits");
    let file = dir.join("limit-history.json");
    let mut h = rig(Some(file.clone()));
    h.apply(Some(&limits("2027-01-15T08:00:00.000Z", 10.0, R)));
    assert_eq!(h.next_flush_at(), Some(1_800_000_060_000));
    assert!(h.poll(1_800_000_060_000));
    let raw: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(raw["version"], 2);
    assert!(raw["byHome"]["sys"]["fiveHour"]["samples"].is_array());
    let mut again = rig(Some(file));
    again.load();
    assert_eq!(five(&again, "sys").samples, five(&h, "sys").samples);
    assert_eq!(five(&again, "sys").resets_at, five(&h, "sys").resets_at);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn v1_file_moves_under_the_system_key_and_garbage_is_skipped() {
    let dir = temp_dir("limits-v1");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("limit-history.json");
    fs::write(&file, r#"{"fiveHour":{"resetsAt":"2027-01-15T12:00:00.000Z","samples":[{"at":1,"pct":2},{"at":"x","pct":1},null]},"sevenDay":{"samples":5}}"#).unwrap();
    let mut h = rig(Some(file.clone()));
    h.load();
    assert_eq!(h.homes.len(), 1);
    assert_eq!(five(&h, "sys").samples, samples(&[(1.0, 2.0)]));
    assert!(h.homes["sys"].windows[1].samples.is_empty());
    fs::write(&file, "{not json").unwrap();
    let mut broken = rig(Some(file.clone()));
    broken.load();
    assert!(broken.homes.is_empty());
    fs::write(&file, r#"{"version":2,"byHome":{"k":{"fiveHour":{"samples":[{"at":3,"pct":4}]}},"j":5}}"#).unwrap();
    let mut v2 = rig(Some(file));
    v2.load();
    assert_eq!(five(&v2, "k").samples, samples(&[(3.0, 4.0)]));
    assert!(v2.homes["j"].windows[0].samples.is_empty());
    let _ = fs::remove_dir_all(&dir);
}
