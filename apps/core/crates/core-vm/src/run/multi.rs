use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub const MULTI_MAX: usize = 3;
pub const MULTI_SETTLE_MS: u64 = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VariantId {
    Light,
    Dark,
    Font,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantSpec {
    pub id: VariantId,
    pub night: Option<bool>,
    pub font_scale: Option<f64>,
}

pub fn variants() -> [VariantSpec; 3] {
    [
        VariantSpec { id: VariantId::Light, night: Some(false), font_scale: None },
        VariantSpec { id: VariantId::Dark, night: Some(true), font_scale: None },
        VariantSpec { id: VariantId::Font, night: None, font_scale: Some(1.3) },
    ]
}

pub fn variant_of(id: VariantId) -> VariantSpec {
    let [light, dark, font] = variants();
    match id {
        VariantId::Light => light,
        VariantId::Dark => dark,
        VariantId::Font => font,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MultiStage {
    Waiting,
    Building,
    Installing,
    Variant,
    Launching,
    Capturing,
    Done,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildInfo {
    pub apk: String,
    pub app_id: String,
    pub activity: Option<String>,
}

pub type Step = Result<(), String>;
pub type Call<T> = Result<T, String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildResult {
    Ok(BuildInfo),
    Fail { error: String, built: Option<BuildInfo> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureResult {
    Ok { png: String, width: u32, height: u32 },
    Fail(String),
}

pub trait MultiDeps {
    fn build(&self, device_id: &str) -> Call<BuildResult>;
    fn install(&self, device_id: &str, apk: &str) -> Call<Step>;
    fn open(&self, device_id: &str, info: &BuildInfo) -> Call<Step>;
    fn apply(&self, device_id: &str, variant: &VariantSpec) -> Call<Step>;
    fn restore(&self, device_id: &str) -> Call<Step>;
    fn capture(&self, device_id: &str) -> Call<CaptureResult>;
    fn wait(&self, ms: u64);
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    pub device_id: String,
    pub variant: VariantId,
    pub stage: MultiStage,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub png: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiOutcome {
    pub shots: Vec<Shot>,
    pub restore_failed: Vec<String>,
}

pub type OnStage<'a> = &'a mut dyn FnMut(&str, MultiStage, Option<&str>);

pub struct MultiRunOptions<'a> {
    pub devices: &'a [String],
    pub variant: &'a VariantSpec,
    pub deps: &'a dyn MultiDeps,
    pub is_cancelled: &'a dyn Fn() -> bool,
    pub on_stage: Option<OnStage<'a>>,
}

pub fn pick_devices(ids: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in ids {
        if !out.contains(id) {
            out.push(id.clone());
        }
    }
    out.truncate(MULTI_MAX);
    out
}

struct Runner<'a> {
    variant: &'a VariantSpec,
    deps: &'a dyn MultiDeps,
    is_cancelled: &'a dyn Fn() -> bool,
    on_stage: Option<OnStage<'a>>,
    shots: HashMap<String, Shot>,
    restore_failed: Vec<String>,
}

impl Runner<'_> {
    fn stage(&mut self, id: &str, s: MultiStage, error: Option<&str>) {
        if let Some(cb) = self.on_stage.as_mut() {
            cb(id, s, error);
        }
    }

    fn finish(&mut self, id: &str, stage: MultiStage, error: Option<String>, capture: Option<(String, u32, u32)>) {
        let (png, width, height) = capture.map_or((None, None, None), |(p, w, h)| (Some(p), Some(w), Some(h)));
        let shot = Shot { device_id: id.to_string(), variant: self.variant.id, stage, error: error.clone(), png, width, height };
        self.shots.insert(id.to_string(), shot);
        self.stage(id, stage, error.as_deref());
    }

    fn fail(&mut self, id: &str, error: &str) {
        self.finish(id, MultiStage::Failed, Some(error.to_string()), None);
    }

    fn cancelled(&mut self, id: &str) {
        self.finish(id, MultiStage::Cancelled, None, None);
    }

    fn halt(&mut self, id: &str) -> bool {
        if !(self.is_cancelled)() {
            return false;
        }
        self.cancelled(id);
        true
    }

    fn steps(&mut self, id: &str, info: &BuildInfo, own_build: bool, applied: &mut bool) -> Call<()> {
        if self.halt(id) {
            return Ok(());
        }
        if !own_build {
            self.stage(id, MultiStage::Installing, None);
            if let Err(e) = self.deps.install(id, &info.apk)? {
                self.fail(id, &e);
                return Ok(());
            }
            if self.halt(id) {
                return Ok(());
            }
        }
        self.stage(id, MultiStage::Variant, None);
        *applied = true;
        if let Err(e) = self.deps.apply(id, self.variant)? {
            self.fail(id, &e);
            return Ok(());
        }
        if self.halt(id) {
            return Ok(());
        }
        if !own_build {
            self.stage(id, MultiStage::Launching, None);
            if let Err(e) = self.deps.open(id, info)? {
                self.fail(id, &e);
                return Ok(());
            }
            if self.halt(id) {
                return Ok(());
            }
        }
        self.stage(id, MultiStage::Capturing, None);
        self.deps.wait(MULTI_SETTLE_MS);
        if self.halt(id) {
            return Ok(());
        }
        match self.deps.capture(id)? {
            CaptureResult::Fail(e) => self.fail(id, &e),
            CaptureResult::Ok { png, width, height } => self.finish(id, MultiStage::Done, None, Some((png, width, height))),
        }
        Ok(())
    }

    fn device(&mut self, id: &str, info: &BuildInfo, own_build: bool) {
        let mut applied = false;
        if let Err(e) = self.steps(id, info, own_build, &mut applied) {
            self.fail(id, &e);
        }
        if applied && !matches!(self.deps.restore(id), Ok(Ok(()))) {
            self.restore_failed.push(id.to_string());
        }
    }

    fn outcome(&self, ids: &[String]) -> MultiOutcome {
        let shots = ids
            .iter()
            .map(|id| {
                self.shots.get(id).cloned().unwrap_or(Shot { device_id: id.clone(), variant: self.variant.id, stage: MultiStage::Cancelled, error: None, png: None, width: None, height: None })
            })
            .collect();
        MultiOutcome { shots, restore_failed: self.restore_failed.clone() }
    }
}

pub fn run_many(opts: MultiRunOptions<'_>) -> MultiOutcome {
    let ids = pick_devices(opts.devices);
    let mut r = Runner { variant: opts.variant, deps: opts.deps, is_cancelled: opts.is_cancelled, on_stage: opts.on_stage, shots: HashMap::new(), restore_failed: Vec::new() };
    let Some((first, others)) = ids.split_first() else { return r.outcome(&ids) };
    for id in &ids {
        r.stage(id, MultiStage::Waiting, None);
    }
    r.stage(first, MultiStage::Building, None);
    let built = r.deps.build(first).unwrap_or_else(|error| BuildResult::Fail { error, built: None });
    if (r.is_cancelled)() {
        for id in &ids {
            r.cancelled(id);
        }
        return r.outcome(&ids);
    }
    let (info, own_ok) = match &built {
        BuildResult::Ok(info) => (Some(info.clone()), true),
        BuildResult::Fail { built, .. } => (built.clone(), false),
    };
    let Some(info) = info else {
        let why = match &built {
            BuildResult::Fail { error, .. } => error.clone(),
            BuildResult::Ok(_) => "build".to_string(),
        };
        for id in &ids {
            r.fail(id, &why);
        }
        return r.outcome(&ids);
    };
    if let BuildResult::Fail { error, .. } = &built {
        r.fail(first, error);
    }
    let mut work: Vec<(&String, bool)> = Vec::new();
    if own_ok {
        work.push((first, true));
    }
    work.extend(others.iter().map(|id| (id, false)));
    for (id, own) in work {
        r.device(id, &info, own);
    }
    r.outcome(&ids)
}

pub fn shot_file_name(device: &str, variant: &str) -> String {
    let mut name = String::new();
    let mut gap = false;
    for c in device.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-') {
            name.push(c);
            gap = false;
        } else if !gap {
            name.push('-');
            gap = true;
        }
    }
    if name.is_empty() {
        name.push_str("device");
    }
    format!("{name}-{variant}.png")
}

pub fn ratio_of(width: Option<f64>, height: Option<f64>) -> String {
    match (width, height) {
        (Some(w), Some(h)) if w != 0.0 && h != 0.0 => format!("{} / {}", crate::js::js_num(w), crate::js::js_num(h)),
        _ => "9 / 19.5".to_string(),
    }
}

pub const STAGE_ACTIVE: [MultiStage; 5] = [MultiStage::Building, MultiStage::Installing, MultiStage::Variant, MultiStage::Launching, MultiStage::Capturing];

pub fn stage_tone(stage: MultiStage) -> &'static str {
    match stage {
        s if STAGE_ACTIVE.contains(&s) => "busy",
        MultiStage::Done => "ok",
        MultiStage::Failed => "error",
        MultiStage::Cancelled => "muted",
        _ => "wait",
    }
}

pub fn pick_toggle(selected: &[String], id: &str, max: usize) -> Vec<String> {
    if selected.iter().any(|x| x == id) {
        return selected.iter().filter(|x| *x != id).cloned().collect();
    }
    let mut out = selected.to_vec();
    if selected.len() < max {
        out.push(id.to_string());
    }
    out
}
