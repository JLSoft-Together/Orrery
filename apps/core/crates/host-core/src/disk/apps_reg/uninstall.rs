use super::*;

pub(super) fn system_root(env: &HashMap<String, String>) -> String {
    env.get("systemroot").cloned().unwrap_or_else(|| "C:\\Windows".into())
}

pub fn wait_with_timeout(child: &mut std::process::Child, max: Duration) -> Option<std::process::ExitStatus> {
    let end = Instant::now() + max;
    loop {
        match child.try_wait() {
            Ok(Some(st)) => return Some(st),
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

pub fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

pub(super) fn export_key(exe: &str, key: &str, file: &Path) -> bool {
    let Ok(mut child) = hidden(Command::new(exe).args(["export", key]).arg(file).arg("/y").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())).spawn() else { return false };
    wait_with_timeout(&mut child, Duration::from_secs(30)).is_some_and(|s| s.success())
}

pub fn read_registry_text(env: &HashMap<String, String>) -> Option<Vec<(RegSource, String)>> {
    let dir: PathBuf = std::env::temp_dir().join(format!("orrery-apps-{}", crate::disk::organize_log::hex(6)));
    std::fs::create_dir_all(&dir).ok()?;
    let exe = format!("{}\\System32\\reg.exe", system_root(env));
    let handles: Vec<_> = REG_SOURCES
        .iter()
        .enumerate()
        .map(|(i, src)| {
            let (exe, file, src) = (exe.clone(), dir.join(format!("k{i}.reg")), *src);
            std::thread::spawn(move || export_key(&exe, src.key, &file).then(|| std::fs::read(&file).ok().map(|b| (src, decode_reg(&b)))).flatten())
        })
        .collect();
    let out: Vec<(RegSource, String)> = handles.into_iter().filter_map(|h| h.join().ok().flatten()).collect();
    let _ = std::fs::remove_dir_all(&dir);
    (!out.is_empty()).then_some(out)
}

pub fn read_fixture_text(dir: &Path) -> Option<Vec<(RegSource, String)>> {
    Some(REG_SOURCES.iter().enumerate().filter_map(|(i, src)| std::fs::read(dir.join(format!("k{i}.reg"))).ok().map(|b| (*src, decode_reg(&b)))).collect())
}

pub fn read_windows_apps(texts: Option<Vec<(RegSource, String)>>, env: &HashMap<String, String>) -> Option<Vec<App>> {
    let texts = texts?;
    let mut all = Vec::new();
    for (src, text) in &texts {
        all.extend(apps_from_keys(&parse_reg_export(text), src, env));
    }
    Some(dedupe(all))
}

#[derive(Clone, Debug, PartialEq)]
pub struct UninstallPlan {
    pub file: String,
    pub args: String,
    pub display: String,
}

pub(super) const SHELLS: [&str; 14] = ["cmd.exe", "powershell.exe", "pwsh.exe", "wscript.exe", "cscript.exe", "mshta.exe", "bash.exe", "wsl.exe", "conhost.exe", "explorer.exe", "start.exe", "forfiles.exe", "schtasks.exe", "regsvr32.exe"];

pub(super) fn unsafe_text(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '&' | '|' | '<' | '>' | '^' | '`' | '\r' | '\n' | '\0'))
}

pub(super) fn win_ext(p: &str) -> bool {
    let base = p.rsplit(['\\', '/']).next().unwrap_or(p);
    matches!(base.rfind('.'), Some(i) if i > 0 && i + 1 < base.len())
}

pub(super) fn win_normalize(p: &str) -> String {
    crate::disk::guard::normalize(p, crate::disk::guard::Plat::Win)
}

pub(super) fn resolve_exe(name: &str, env: &HashMap<String, String>, exists: &dyn Fn(&str) -> bool) -> Option<String> {
    let with_exe = |p: String| if win_ext(&p) { vec![p] } else { vec![p.clone(), format!("{p}.exe")] };
    let b = name.as_bytes();
    let abs = (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\') || name.starts_with("\\\\");
    if abs {
        return with_exe(win_normalize(name)).into_iter().find(|c| exists(c));
    }
    if name.contains(['\\', '/']) {
        return None;
    }
    with_exe(format!("{}\\System32\\{name}", system_root(env))).into_iter().find(|c| exists(c))
}

pub(super) fn msi_guid(args: &str) -> Option<String> {
    let a = args.strip_prefix('/')?;
    let first = a.chars().next()?;
    if !matches!(first, 'I' | 'i' | 'X' | 'x') {
        return None;
    }
    let g = a[1..].trim_start();
    let ok = g.len() == 38 && g.starts_with('{') && g.ends_with('}') && {
        let inner = &g[1..37];
        let parts: Vec<&str> = inner.split('-').collect();
        parts.len() == 5 && parts.iter().zip([8, 4, 4, 4, 12]).all(|(p, n)| p.len() == n && p.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    ok.then(|| g.to_uppercase())
}

pub fn parse_uninstall(cmd: Option<&str>, env: &HashMap<String, String>, exists: &dyn Fn(&str) -> bool) -> Result<UninstallPlan, &'static str> {
    let raw = cmd.unwrap_or("").trim();
    if raw.is_empty() {
        return Err("empty");
    }
    if unsafe_text(raw) {
        return Err("unsafe");
    }
    let text = expand_env(raw, env);
    if unsafe_text(&text) {
        return Err("unsafe");
    }
    let (file, args) = if let Some(body) = text.strip_prefix('"') {
        let end = body.find('"').ok_or("unsafe")?;
        let rest = &body[end + 1..];
        if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
            return Err("unsafe");
        }
        let file = resolve_exe(&body[..end], env, exists).ok_or("missing")?;
        (file, rest.trim().to_owned())
    } else {
        let parts: Vec<&str> = text.split_whitespace().collect();
        let mut found = None;
        for i in 1..=parts.len() {
            let cand = parts[..i].join(" ");
            if i > 1 && !cand.to_lowercase().ends_with(".exe") {
                continue;
            }
            if let Some(hit) = resolve_exe(&cand, env, exists) {
                found = Some((hit, parts[i..].join(" ")));
                break;
            }
        }
        found.ok_or("missing")?
    };
    if args.matches('"').count() % 2 != 0 {
        return Err("unsafe");
    }
    let base = file.rsplit(['\\', '/']).next().unwrap_or(&file).to_lowercase();
    if SHELLS.contains(&base.as_str()) || !base.ends_with(".exe") {
        return Err("shell");
    }
    if base == "msiexec.exe" {
        let guid = msi_guid(&args).ok_or("msi")?;
        let msi = format!("{}\\System32\\msiexec.exe", system_root(env));
        if !exists(&msi) {
            return Err("missing");
        }
        return Ok(UninstallPlan { display: format!("\"{msi}\" /X{guid}"), file: msi, args: format!("/X{guid}") });
    }
    let display = if args.is_empty() { format!("\"{file}\"") } else { format!("\"{file}\" {args}") };
    Ok(UninstallPlan { file, args, display })
}

#[cfg(windows)]
pub fn launch(plan: &UninstallPlan, env: &HashMap<String, String>) -> bool {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new(&plan.file);
    if !plan.args.is_empty() {
        cmd.raw_arg(&plan.args);
    }
    cmd.creation_flags(0x0000_0008 | 0x0000_0200).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    match cmd.spawn() {
        Ok(_) => return true,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return false,
        Err(_) => {}
    }
    let ps = format!("{}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe", system_root(env));
    let script = "if ($env:ORRERY_UNINST_ARGS) { Start-Process -FilePath $env:ORRERY_UNINST_FILE -ArgumentList $env:ORRERY_UNINST_ARGS } else { Start-Process -FilePath $env:ORRERY_UNINST_FILE }";
    let Ok(mut child) = hidden(Command::new(ps).args(["-NoProfile", "-NonInteractive", "-Command", script]).env("ORRERY_UNINST_FILE", &plan.file).env("ORRERY_UNINST_ARGS", &plan.args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())).spawn() else { return false };
    wait_with_timeout(&mut child, Duration::from_secs(120)).is_some_and(|s| s.success())
}

#[cfg(not(windows))]
pub fn launch(_plan: &UninstallPlan, _env: &HashMap<String, String>) -> bool {
    false
}
