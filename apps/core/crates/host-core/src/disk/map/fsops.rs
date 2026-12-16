use super::*;

pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub(super) fn confirm_delete(core: &HostCore, ask: &Ask, second: bool) -> bool {
    if e2e_auto_confirm() {
        return true;
    }
    let b = delete_box(ask, second, &core.locale(), cfg!(target_os = "macos"));
    core.ask_ok(&b.message, &b.detail, &b.ok, &b.cancel)
}

pub(super) fn io_reason(e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => "ENOENT".into(),
        std::io::ErrorKind::PermissionDenied => "EPERM".into(),
        _ => clip(&e.to_string().split_whitespace().collect::<Vec<_>>().join(" "), 200),
    }
}

pub fn trash_path(p: &str) -> Result<(), String> {
    if std::fs::symlink_metadata(p).is_err() {
        return Err("ENOENT".into());
    }
    trash::delete(p).map_err(|e| {
        let msg = e.to_string();
        if msg.is_empty() {
            "failed".into()
        } else {
            clip(&msg.split_whitespace().collect::<Vec<_>>().join(" "), 200)
        }
    })
}

pub(super) fn remove_once(p: &str) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(p)?;
    if meta.file_type().is_symlink() {
        return std::fs::remove_file(p).or_else(|_| std::fs::remove_dir(p));
    }
    if meta.is_dir() {
        std::fs::remove_dir_all(p)
    } else {
        std::fs::remove_file(p)
    }
}

pub fn remove_path(p: &str) -> Result<(), String> {
    let mut last = None;
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        match remove_once(p) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && attempt == 0 => return Err("ENOENT".into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => last = Some(e),
        }
    }
    Err(last.map_or("failed".into(), |e| io_reason(&e)))
}

pub(super) fn dir_size(p: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(p) else { return 0 };
    rd.flatten()
        .map(|e| match e.path().symlink_metadata() {
            Ok(m) if m.file_type().is_symlink() => 0,
            Ok(m) if m.is_dir() => dir_size(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

pub fn measure_rest(p: &str) -> Option<u64> {
    match std::fs::symlink_metadata(p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(0),
        Err(_) => None,
        Ok(m) if m.file_type().is_symlink() => Some(0),
        Ok(m) if m.is_dir() => Some(dir_size(Path::new(p))),
        Ok(m) => Some(m.len()),
    }
}

pub(super) fn user_dir(core: &HostCore, dir: UserDir) -> Option<PathBuf> {
    core.ui().user_dir(dir)
}

pub fn home_of(core: &HostCore) -> String {
    user_dir(core, UserDir::Home).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn webview_dir(core: &HostCore) -> PathBuf {
    std::env::var("CCM_SHELL_WEBVIEW_DIR").ok().filter(|v| !v.is_empty()).map_or_else(|| core.data_dir.join("shell-webview"), PathBuf::from)
}

pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf))
}

pub fn app_data_dirs(core: &HostCore) -> Vec<PathBuf> {
    [UserDir::AppData, UserDir::AppLocalData].into_iter().filter_map(|d| user_dir(core, d)).collect()
}

pub fn legacy_config_dir(core: &HostCore) -> Option<PathBuf> {
    user_dir(core, UserDir::Config).map(|c| c.join("Agent Monitor"))
}

pub(super) fn to_strings(dirs: Vec<PathBuf>) -> Vec<String> {
    dirs.into_iter().map(|d| d.to_string_lossy().into_owned()).filter(|s| !s.is_empty()).collect()
}

pub fn keep_of(core: &HostCore) -> Vec<String> {
    let user = [UserDir::Document, UserDir::Desktop, UserDir::Download, UserDir::Picture, UserDir::Audio, UserDir::Video];
    let mut out: Vec<PathBuf> = user.into_iter().filter_map(|d| user_dir(core, d)).collect();
    out.extend(app_data_dirs(core));
    out.extend(legacy_config_dir(core));
    out.push(core.data_dir.clone());
    out.push(webview_dir(core));
    out.extend(exe_dir());
    to_strings(out)
}

pub fn app_dirs(core: &HostCore) -> Vec<String> {
    let mut out = app_data_dirs(core);
    out.extend(legacy_config_dir(core));
    out.push(core.data_dir.clone());
    out.push(webview_dir(core));
    out.extend(exe_dir());
    to_strings(out)
}
