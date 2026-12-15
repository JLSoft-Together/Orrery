use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;
use std::time::Duration;

use serde_json::{json, Value};

use crate::core::HostCore;
use crate::sync::lock;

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

pub fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

pub fn mac_bundle_of(exe: &str) -> Option<String> {
    exe.find(".app/Contents/MacOS/").filter(|i| *i > 0).map(|i| exe[..i + 4].to_owned())
}

pub fn mac_script(pid: u32, mount: &str, src_app: &str, dest_app: &str) -> String {
    let next = format!("{dest_app}.ccm-new");
    [
        "#!/bin/sh".to_owned(),
        format!("while kill -0 {pid} 2>/dev/null; do sleep 0.5; done"),
        format!("rm -rf {}", sh_quote(&next)),
        format!("if ditto {} {}; then", sh_quote(src_app), sh_quote(&next)),
        format!("  rm -rf {} && mv {} {}", sh_quote(dest_app), sh_quote(&next), sh_quote(dest_app)),
        "fi".to_owned(),
        format!("rm -rf {}", sh_quote(&next)),
        format!("xattr -dr com.apple.quarantine {} 2>/dev/null", sh_quote(dest_app)),
        format!("hdiutil detach {} -quiet || hdiutil detach {} -force -quiet", sh_quote(mount), sh_quote(mount)),
        format!("open {}", sh_quote(dest_app)),
        "rm -f \"$0\"".to_owned(),
        String::new(),
    ]
    .join("\n")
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

pub fn accept_update_file(raw: &str, data_dir: &Path, windows: bool) -> Option<PathBuf> {
    if raw.is_empty() {
        return None;
    }
    let root = std::fs::canonicalize(data_dir.join("updates")).ok()?;
    let file = std::fs::canonicalize(raw).ok()?;
    let name = file.file_name()?.to_str()?;
    (file.parent()? == root && file.is_file() && update_name_ok(name, windows)).then_some(file)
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

fn run(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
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

fn prepare_mac(file: &Path, data_dir: &Path) -> Result<Prepared, &'static str> {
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
    let m = mount.to_string_lossy().into_owned();
    if !run("hdiutil", &["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint", &m, &file.to_string_lossy()]) {
        return Err("install");
    }
    let app = std::fs::read_dir(&mount).ok().and_then(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| n.ends_with(".app")));
    let script = app.map(|a| mac_script(pid, &m, &mount.join(a).to_string_lossy(), &bundle.to_string_lossy()));
    let sh = work.join(format!("install-{pid}-{stamp}.sh"));
    let written = script.is_some_and(|s| write_private_new(&sh, &s).is_ok());
    if !written {
        run("hdiutil", &["detach", &m, "-force", "-quiet"]);
        return Err("install");
    }
    Ok(Prepared::Mac(sh))
}

pub fn prepare_file(data_dir: &Path, p: &Value) -> Result<Prepared, &'static str> {
    let raw = p.get("file").and_then(Value::as_str).unwrap_or_default();
    let file = accept_update_file(raw, data_dir, cfg!(windows)).ok_or("install")?;
    if cfg!(windows) {
        Ok(Prepared::Nsis(file))
    } else {
        prepare_mac(&file, data_dir)
    }
}

fn prepare(core: &HostCore, p: &Value) -> Value {
    match prepare_file(&core.data_dir, p) {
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
        "update.env" => env_value(cfg!(debug_assertions), cfg!(windows), std::env::var("CCM_UPDATE_FEED").is_ok_and(|v| !v.is_empty())),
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
