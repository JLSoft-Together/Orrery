use super::adb::{fail, Adb};
use super::bundle::{Archive, BundleError, Limits, LIMITS};
use super::bundle_plan::{plan, Expansion, Plan};
use super::bundle_select::{Profile, ABIS};
use super::bundle_session::{self, Pace};
use super::bundle_stage::{free_space, Quota, Staging};
use super::install::{classify_install, BUNDLE_INSTALL_MS};
use super::parse::{err, err_detail, ok};
use super::toggles::{is_package, parse_density, sh_quote};
use crate::apk::axml::{manifest_summary, parse_axml};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub const MAX_INSTALL_MS: u64 = 1_800_000;
const MANIFEST_MAX: u64 = 16 * 1024 * 1024;
const DEFAULT_DENSITY: u32 = 480;

#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub quota: Quota,
    pub pace: Pace,
}

impl Config {
    pub fn for_dir(temp: &Path) -> Config {
        Config { quota: Quota { total: LIMITS.total, free: free_space(temp) }, pace: Pace { base_ms: BUNDLE_INSTALL_MS, max_ms: MAX_INSTALL_MS } }
    }
}

fn device_text(adb: &Adb, id: &str, args: &[&str]) -> Result<String, Value> {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    match adb.shell(id, &args, None) {
        None => Err(err("adb-missing")),
        Some(r) if r.timed_out => Err(err("timeout")),
        Some(r) if r.code != Some(0) => Err(fail(classify_install(&r.out).unwrap_or("other"), &r.out)),
        Some(r) => Ok(r.out.trim().to_string()),
    }
}

fn profile(adb: &Adb, id: &str) -> Result<Profile, Value> {
    let sdk = device_text(adb, id, &["getprop", "ro.build.version.sdk"])?.parse().map_err(|_| err_detail("other", "sdk"))?;
    let abis: Vec<String> = device_text(adb, id, &["getprop", "ro.product.cpu.abilist"])?.split(',').map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect();
    if abis.is_empty() {
        return Err(err_detail("other", "abilist"));
    }
    let (physical, forced) = parse_density(&device_text(adb, id, &["wm", "density"])?);
    let density = forced.or(physical).and_then(|d| u32::try_from(d).ok()).unwrap_or(DEFAULT_DENSITY);
    Ok(Profile { sdk, abis, density })
}

struct Identity {
    package: String,
    version: Option<String>,
}

fn identity(apk: &Path) -> Result<Identity, BundleError> {
    let mut a = Archive::open(apk, Limits { entries: crate::apk::zip::MAX_ENTRIES, total: u64::MAX }).map_err(|_| BundleError::Bad)?;
    let raw = a.read("AndroidManifest.xml", MANIFEST_MAX).map_err(|_| BundleError::Bad)?;
    let summary = manifest_summary(parse_axml(&raw).as_ref());
    let package = summary["pkg"].as_str().filter(|p| is_package(p)).map(str::to_string).ok_or(BundleError::Bad)?;
    Ok(Identity { package, version: summary["versionName"].as_str().map(str::to_string) })
}

pub fn obb_remote(target: &str, package: &str) -> Option<String> {
    let name = target.strip_prefix("Android/obb/")?.strip_prefix(package)?.strip_prefix('/')?;
    let plain = name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    (plain && !name.starts_with('.') && name.ends_with(".obb")).then(|| format!("/sdcard/Android/obb/{package}/{name}"))
}

fn remotes<'a>(plan: &'a Plan, package: &str) -> Result<Vec<(&'a Expansion, String)>, BundleError> {
    if plan.declared.as_deref().is_some_and(|d| d != package) {
        return Err(BundleError::Bad);
    }
    plan.expansions.iter().map(|x| obb_remote(&x.target, package).map(|r| (x, r)).ok_or(BundleError::Unsafe)).collect()
}

fn need<'a>(archive: &Archive, entries: impl Iterator<Item = &'a str>) -> u64 {
    entries.filter_map(|e| archive.find(e)).fold(0, |sum, e| sum.saturating_add(e.size))
}

struct Staged {
    package: String,
    apks: Vec<PathBuf>,
    obbs: Vec<(PathBuf, String)>,
}

fn stage(archive: &mut Archive, plan: &Plan, staging: &mut Staging) -> Result<Staged, BundleError> {
    let mut apks = Vec::new();
    for (i, part) in plan.parts.iter().enumerate() {
        apks.push(staging.take(archive, &part.entry, &format!("split-{i}.apk"))?);
    }
    let package = identity(apks.first().ok_or(BundleError::NoSplit)?)?.package;
    let mut obbs = Vec::new();
    for (i, (x, remote)) in remotes(plan, &package)?.into_iter().enumerate() {
        obbs.push((staging.take(archive, &x.entry, &format!("expansion-{i}.obb"))?, remote));
    }
    Ok(Staged { package, apks, obbs })
}

fn push_obbs(adb: &Adb, id: &str, staged: &Staged, pace: Pace, alive: &dyn Fn()) -> Result<(), Value> {
    if staged.obbs.is_empty() {
        return Ok(());
    }
    let dir = sh_quote(&format!("/sdcard/Android/obb/{}", staged.package));
    device_text(adb, id, &["mkdir", "-p", &dir]).map_err(|v| fail("obb-failed", v["detail"].as_str().unwrap_or("mkdir")))?;
    for (local, remote) in &staged.obbs {
        alive();
        let size = local.metadata().map(|m| m.len()).unwrap_or(0);
        let local = local.to_string_lossy();
        match adb.run(&["-s", id, "push", &local, remote], pace.for_bytes(size)) {
            None => return Err(err("adb-missing")),
            Some(r) if r.timed_out => return Err(fail("obb-failed", "timeout")),
            Some(r) if r.code != Some(0) => return Err(fail("obb-failed", &r.out)),
            Some(_) => {}
        }
    }
    Ok(())
}

fn refused(e: BundleError) -> Value {
    err(e.code())
}

fn with_skipped(mut reply: Value, skipped: &[String]) -> Value {
    if !skipped.is_empty() {
        reply["skipped"] = json!(skipped);
    }
    reply
}

pub fn install_in(adb: &Adb, id: &str, path: &str, temp: &Path, config: Config) -> Value {
    let run = || -> Result<Vec<String>, Value> {
        let mut archive = Archive::open(Path::new(path), LIMITS).map_err(refused)?;
        let device = profile(adb, id)?;
        let plan = plan(&mut archive, &device).map_err(refused)?;
        let entries = plan.parts.iter().map(|p| p.entry.as_str()).chain(plan.expansions.iter().map(|x| x.entry.as_str()));
        config.quota.admit(need(&archive, entries)).map_err(refused)?;
        let mut staging = Staging::create(temp, config.quota.total).map_err(refused)?;
        let staged = stage(&mut archive, &plan, &mut staging).map_err(refused)?;
        let alive = || staging.alive();
        bundle_session::install(adb, id, &staged.apks, config.pace, &alive)?;
        push_obbs(adb, id, &staged, config.pace, &alive)?;
        Ok(plan.skipped)
    };
    match run() {
        Ok(skipped) => with_skipped(ok(), &skipped),
        Err(v) => v,
    }
}

pub fn install(adb: &Adb, id: &str, path: &str) -> Value {
    let temp = std::env::temp_dir();
    install_in(adb, id, path, &temp, Config::for_dir(&temp))
}

pub fn info_in(path: &str, temp: &Path, quota: Quota) -> Value {
    let run = || -> Result<Value, BundleError> {
        let mut archive = Archive::open(Path::new(path), LIMITS)?;
        let any = Profile { sdk: u32::MAX, abis: ABIS.iter().map(|a| a.to_string()).collect(), density: DEFAULT_DENSITY };
        let plan = plan(&mut archive, &any)?;
        let base = plan.parts.first().ok_or(BundleError::NoSplit)?;
        quota.admit(need(&archive, std::iter::once(base.entry.as_str())))?;
        let mut staging = Staging::create(temp, quota.total)?;
        let found = identity(&staging.take(&mut archive, &base.entry, "split-0.apk")?)?;
        remotes(&plan, &found.package)?;
        let size = std::fs::metadata(path).map_err(|_| BundleError::Io)?.len();
        Ok(with_skipped(json!({"ok": true, "pkg": found.package, "versionName": found.version, "fileSize": size, "obb": !plan.expansions.is_empty()}), &plan.skipped))
    };
    run().unwrap_or_else(refused)
}

pub fn info(path: &str) -> Value {
    let temp = std::env::temp_dir();
    info_in(path, &temp, Config::for_dir(&temp).quota)
}
