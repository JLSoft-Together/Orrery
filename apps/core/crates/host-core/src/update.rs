use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;
use std::time::Duration;

use serde_json::{json, Value};

use crate::channel::Channel;
use crate::core::HostCore;
use crate::sync::lock;

pub mod error;
pub mod feed;
pub mod plan;
pub mod verify;

use error::UpdateError;
use plan::{Runner, SysRunner};

const RESTART_DELAY: Duration = Duration::from_millis(200);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Prepared {
    Nsis(PathBuf),
    Mac(PathBuf),
}

pub fn install_kind(debug: bool, windows: bool) -> &'static str {
    match (debug, windows) {
        (true, _) => "dev",
        (false, true) => "nsis",
        (false, false) => "mac",
    }
}

fn arch() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        other => other,
    }
}

pub fn env_value(debug: bool, windows: bool, test_feed: bool) -> Value {
    let kind = install_kind(debug, windows);
    let asset = if kind == "dev" { install_kind(false, windows) } else { kind };
    json!({ "kind": kind, "assetKind": asset, "canDownload": if kind == "dev" { test_feed } else { true }, "arch": arch() })
}

pub fn feed_url(channel: Channel) -> String {
    format!("https://github.com/JLSoft-Together/Orrery/releases/download/{}/latest.json", channel.feed())
}

pub fn env_for(channel: Channel, debug: bool, windows: bool, test_feed: bool) -> Value {
    let mut v = env_value(debug, windows, test_feed);
    if let Some(o) = v.as_object_mut() {
        o.insert("feed".into(), json!(feed_url(channel)));
        o.insert("channel".into(), json!(channel.id()));
    }
    v
}

pub fn env_signed(mut v: Value, signed: bool) -> Value {
    if let Some(o) = v.as_object_mut() {
        o.insert("signed".into(), json!(signed));
    }
    v
}

pub fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

pub fn mac_bundle_of(exe: &str) -> Option<String> {
    exe.find(".app/Contents/MacOS/").filter(|i| *i > 0).map(|i| exe[..i + 4].to_owned())
}

pub fn mac_script(pid: u32, mount: &str, src_app: &str, dest_app: &str) -> String {
    plan::render_sh(&plan::mac_apply_plan(pid, Path::new(mount), Path::new(src_app), Path::new(dest_app)))
}

pub fn nsis_args() -> [&'static str; 3] {
    ["/S", "--updated", "--force-run"]
}

pub fn update_name_ok(name: &str, windows: bool) -> bool {
    if !name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_')) {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    let (prefix, native, suffix) = if windows { ("orrery-setup-", "orrery_setup_", ".exe") } else { ("orrery-", "orrery_", ".dmg") };
    let sized = |p: &str| lower.len() > p.len() + suffix.len() && lower.starts_with(p) && lower.ends_with(suffix);
    let native_ok = sized(native) && lower.as_bytes()[native.len()].is_ascii_digit();
    sized(prefix) || native_ok
}

pub fn preview_name_ok(name: &str, windows: bool) -> bool {
    let lower = name.to_ascii_lowercase();
    let (prefix, suffix) = if windows { ("orrery_preview_setup_", ".exe") } else { ("orrery_preview_", ".dmg") };
    name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'))
        && lower.len() > prefix.len() + suffix.len()
        && lower.starts_with(prefix)
        && lower.ends_with(suffix)
        && lower.as_bytes()[prefix.len()].is_ascii_digit()
}

pub fn accept_update_file(raw: &str, data_dir: &Path, windows: bool) -> Option<PathBuf> {
    accept_file_with(raw, data_dir, |n| update_name_ok(n, windows))
}

fn accept_file_with(raw: &str, data_dir: &Path, name_ok: impl Fn(&str) -> bool) -> Option<PathBuf> {
    if raw.is_empty() {
        return None;
    }
    let root = std::fs::canonicalize(data_dir.join("updates")).ok()?;
    let file = std::fs::canonicalize(raw).ok()?;
    let name = file.file_name()?.to_str()?;
    (file.parent()? == root && file.is_file() && name_ok(name)).then_some(file)
}

pub fn inside_data_dir(raw: &str, data_dir: &Path) -> Option<PathBuf> {
    let root = std::fs::canonicalize(data_dir).ok()?;
    let path = Path::new(raw);
    let name = path.file_name()?;
    let parent = std::fs::canonicalize(path.parent()?).ok()?;
    let resolved = parent.join(name);
    if std::fs::symlink_metadata(&resolved).is_ok_and(|m| m.file_type().is_symlink()) {
        return None;
    }
    resolved.starts_with(&root).then_some(resolved)
}

fn writable(p: &Path) -> bool {
    std::fs::metadata(p).is_ok_and(|m| !m.permissions().readonly()) && {
        let probe = p.join(format!(".orrery-write-{}", std::process::id()));
        let ok = std::fs::write(&probe, b"").is_ok();
        let _ = std::fs::remove_file(&probe);
        ok
    }
}

#[cfg(unix)]
fn private_dir(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(path)
}

#[cfg(not(unix))]
fn private_dir(path: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(path)
}

fn make_private_dir(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new().mode(0o700).create(path)
    }
    #[cfg(not(unix))]
    {
        std::fs::create_dir(path)
    }
}

pub fn write_private_new(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(path)?.write_all(text.as_bytes())
}

fn prepare_mac(file: &Path, data_dir: &Path, expected_bundle: Option<&str>) -> Result<Prepared, &'static str> {
    let exe = std::env::current_exe().map_err(|_| "install")?;
    let bundle = mac_bundle_of(&exe.to_string_lossy()).ok_or("install")?;
    let bundle = PathBuf::from(bundle);
    let parent = bundle.parent().ok_or("install")?;
    if !writable(&bundle) || !writable(parent) {
        return Err("mac-readonly");
    }
    let pid = std::process::id();
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let work = data_dir.join("updates");
    private_dir(&work).map_err(|_| "install")?;
    if std::fs::symlink_metadata(&work).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("install");
    }
    let mount = work.join(format!("mnt-{pid}-{stamp}"));
    make_private_dir(&mount).map_err(|_| "install")?;
    let mut runner = SysRunner;
    let steps = plan::mac_prepare(&mut runner, file, &mount, pid, &bundle, expected_bundle).map_err(UpdateError::code)?;
    let sh = work.join(format!("install-{pid}-{stamp}.sh"));
    if write_private_new(&sh, &plan::render_sh(&steps)).is_err() {
        runner.exec(&plan::Step::Detach(mount));
        return Err("install");
    }
    Ok(Prepared::Mac(sh))
}

fn native_prepare_check(channel: Channel, file: &Path, p: &Value, current: &str, work: &Path, key: Option<&str>) -> Result<PathBuf, UpdateError> {
    let text = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or_default();
    let name = file.file_name().and_then(|n| n.to_str()).ok_or(UpdateError::BadName)?;
    let version = text("version");
    if !core_desk::update::semver::is_newer(version, current) {
        return Err(UpdateError::NotNewer);
    }
    feed::check_downloaded_name(channel, feed::Os::current(), arch(), version, name)?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let stage = work.join(format!("stage-{}-{stamp}", std::process::id()));
    make_private_dir(&stage).map_err(|_| UpdateError::Io)?;
    let staged = stage.join(name);
    let r = verify::verify_package(key, text("signature"), p.get("sha256").and_then(Value::as_str), file, name, &staged);
    if r.is_err() {
        let _ = std::fs::remove_dir_all(&stage);
    }
    r.map(|_| staged)
}

pub fn prepare_channel(data_dir: &Path, p: &Value, channel: Channel, current: &str) -> Result<Prepared, &'static str> {
    let raw = p.get("file").and_then(Value::as_str).unwrap_or_default();
    let windows = cfg!(windows);
    let file = accept_file_with(raw, data_dir, |n| update_name_ok(n, windows) || (channel == Channel::Preview && preview_name_ok(n, windows))).ok_or("install")?;
    let key = verify::pubkey_for(channel).ok();
    let file = native_prepare_check(channel, &file, p, current, &data_dir.join("updates"), key.as_deref()).map_err(UpdateError::code)?;
    if cfg!(windows) {
        Ok(Prepared::Nsis(file))
    } else {
        prepare_mac(&file, data_dir, Some(channel.bundle_dir()))
    }
}

fn prepare(core: &HostCore, p: &Value) -> Value {
    match prepare_channel(&core.data_dir, p, Channel::current(), crate::channel::version()) {
        Ok(prep) => {
            *lock(&core.hosts.prepared) = Some(prep);
            json!({ "ok": true })
        }
        Err(e) => json!({ "ok": false, "error": e }),
    }
}

fn launch(prep: &Prepared) -> bool {
    let mut cmd = match prep {
        Prepared::Nsis(file) => {
            let mut c = Command::new(file);
            c.args(nsis_args());
            c
        }
        Prepared::Mac(sh) => {
            let mut c = Command::new("/bin/sh");
            c.arg(sh);
            c
        }
    };
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0000_0008 | 0x0000_0200 | 0x0800_0000);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.spawn().is_ok()
}

fn restart(core: &HostCore, p: &Value) -> bool {
    let Some(prep) = lock(&core.hosts.prepared).clone() else { return false };
    let Some(me) = core.arc() else { return false };
    if !core.may_leave() {
        return false;
    }
    let version = p.get("version").and_then(Value::as_str).unwrap_or_default().to_owned();
    let pending = p.get("pending").cloned().unwrap_or(Value::Null);
    let local = crate::hosts::read_local(core);
    if let Some(desk) = core.desk() {
        let _ = desk.dispatch("desk:backup-write-auto", json!(["pre-update", version, local]));
    }
    if let (Some(file), Some(text)) = (pending.get("file").and_then(Value::as_str), pending.get("text").and_then(Value::as_str)) {
        if let Some(target) = inside_data_dir(file, &core.data_dir) {
            let _ = std::fs::write(target, text);
        }
    }
    std::thread::spawn(move || {
        std::thread::sleep(RESTART_DELAY);
        me.quitting.store(true, Ordering::SeqCst);
        me.flush_drafts();
        me.shutdown();
        let launched = launch(&prep);
        me.ui().quit(!launched);
    });
    true
}

fn open(core: &HostCore, target: &str) {
    let lower = target.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        core.ui().open_url(target);
    } else if Path::new(target).is_absolute() {
        core.ui().open_path(Path::new(target));
    }
}

pub fn call(core: &HostCore, method: &str, p: &Value) -> Option<Value> {
    let text = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
    Some(match method {
        "update.env" => env_signed(
            env_for(Channel::current(), cfg!(debug_assertions), cfg!(windows), cfg!(debug_assertions) && std::env::var("CCM_UPDATE_FEED").is_ok_and(|v| !v.is_empty())),
            verify::pubkey_for(Channel::current()).is_ok(),
        ),
        "update.prepare" => prepare(core, p),
        "update.restart" => json!(restart(core, p)),
        "update.open" => {
            open(core, &text("target"));
            json!(true)
        }
        "update.reveal" => {
            let file = text("file");
            if Path::new(&file).is_absolute() {
                core.ui().reveal(Path::new(&file));
            }
            json!(true)
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod native_tests;

#[cfg(test)]
mod sha_only_tests;
