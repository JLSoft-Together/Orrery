use std::collections::HashSet;

use serde::Serialize;
use serde_json::Value;

use super::ui::{in_root, RunSession};
use crate::agent_tools::prefs::PrefWrite;
use crate::entities::dir_key;

pub const AUTO_APK_KEY: &str = "ccm.run.apkAuto";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApkInfo {
    pub size: f64,
    pub application_id: String,
    pub variant: String,
}

pub fn apk_of(s: Option<&RunSession>) -> Option<ApkInfo> {
    let raw = s?.apk.as_ref()?.as_object()?;
    let text = |k: &str| raw.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    Some(ApkInfo { size: raw.get("size").and_then(Value::as_f64).unwrap_or(0.0), application_id: text("applicationId"), variant: text("variant") })
}

pub fn apk_path_of(s: Option<&RunSession>) -> Option<String> {
    let path = s?.apk.as_ref()?.get("path")?.as_str()?;
    (!path.is_empty()).then(|| path.to_string())
}

pub fn should_auto_offer(prev: Option<&RunSession>, next: &RunSession, roots: &[String], offered: &HashSet<String>) -> bool {
    if apk_of(Some(next)).is_none() || apk_of(prev).is_some() || offered.contains(&next.id) {
        return false;
    }
    roots.iter().any(|r| in_root(&next.cwd, r))
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AutoApk {
    entries: Vec<(String, String)>,
}

impl AutoApk {
    pub fn load(raw: Option<&str>) -> AutoApk {
        let parsed = raw.map_or(Some(Value::Object(Default::default())), |r| serde_json::from_str::<Value>(r).ok());
        let Some(Value::Object(map)) = parsed else { return AutoApk::default() };
        let mut out = AutoApk::default();
        for (k, v) in map {
            if let Value::String(s) = v {
                out.put(k, s);
            }
        }
        out
    }

    fn put(&mut self, key: String, root: String) {
        match self.entries.iter_mut().find(|(k, _)| *k == key) {
            Some(e) => e.1 = root,
            None => self.entries.push((key, root)),
        }
    }

    pub fn roots(&self) -> Vec<String> {
        self.entries.iter().map(|(_, r)| r.clone()).collect()
    }

    pub fn on(&self, root: &str) -> bool {
        let key = dir_key(root);
        self.entries.iter().any(|(k, _)| *k == key)
    }

    pub fn set(&mut self, root: &str, on: bool) -> PrefWrite {
        let key = dir_key(root);
        if on {
            self.put(key, root.to_string());
        } else {
            self.entries.retain(|(k, _)| *k != key);
        }
        PrefWrite { key: AUTO_APK_KEY.into(), value: Some(self.serialize()) }
    }

    pub fn root_for(&self, cwd: &str) -> Option<String> {
        self.entries.iter().map(|(_, r)| r).find(|r| in_root(cwd, r)).cloned()
    }

    fn serialize(&self) -> String {
        let body: Vec<String> = self.entries.iter().map(|(k, v)| format!("{}:{}", Value::String(k.clone()), Value::String(v.clone()))).collect();
        format!("{{{}}}", body.join(","))
    }
}
