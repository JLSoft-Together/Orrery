use super::*;

pub struct RunOut {
    pub ok: bool,
    pub code: Option<String>,
    pub stdout: String,
}

pub fn run(bin: &str, args: &[String], timeout: Duration) -> RunOut {
    let mut cmd = Command::new(bin);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return RunOut { ok: false, code: Some(if e.kind() == std::io::ErrorKind::NotFound { "ENOENT".into() } else { "EXIT".into() }), stdout: String::new() },
    };
    let mut pipe = child.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(p) = pipe.as_mut() {
            let _ = p.take(EXEC_MAX as u64 + 1).read_to_end(&mut buf);
        }
        buf
    });
    let end = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let buf = reader.join().unwrap_or_default();
    let over = buf.len() > EXEC_MAX;
    let stdout = String::from_utf8_lossy(&buf[..buf.len().min(EXEC_MAX)]).into_owned();
    match status {
        None => RunOut { ok: false, code: Some("ETIMEDOUT".into()), stdout },
        Some(_) if over => RunOut { ok: false, code: Some("MAXBUFFER".into()), stdout },
        Some(s) if s.success() => RunOut { ok: true, code: None, stdout },
        Some(_) => RunOut { ok: false, code: Some("EXIT".into()), stdout },
    }
}

pub fn git_tracked(dir: &str, name: &str) -> Option<bool> {
    let args: Vec<String> = ["-C", dir, "-c", "core.quotepath=false", "ls-files", "--", name].iter().map(|s| s.to_string()).collect();
    let r = run("git", &args, Duration::from_secs(15));
    match r.code.as_deref() {
        None => Some(!r.stdout.trim().is_empty()),
        Some("MAXBUFFER") => Some(true),
        _ => None,
    }
}

pub(super) fn mtime_of(p: &str) -> f64 {
    std::fs::metadata(p).map(|m| mtime_ms(&m)).unwrap_or(0.0)
}

pub(super) fn names_of(dir: &str) -> Vec<String> {
    std::fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default()
}

pub fn project_of(owner: &str, root: &str) -> String {
    repo_of(owner, root).map_or_else(|| owner.to_owned(), |r| r.0)
}

pub fn project_touched(owner: &str, root: &str) -> Option<f64> {
    let mut best = 0f64;
    for n in names_of(owner) {
        let low = n.to_lowercase();
        if MARKERS.contains(&low.as_str()) || LOCKFILES.contains(&low.as_str()) {
            best = best.max(mtime_of(&join(owner, &n)));
        }
    }
    match repo_of(owner, root) {
        Some((_, git, true)) => best = best.max(mtime_of(&join(&git, "HEAD"))).max(mtime_of(&join(&git, "index"))),
        Some((_, git, false)) => best = best.max(mtime_of(&git)),
        None => {}
    }
    (best > 0.0).then_some(best)
}

pub fn node_manager(owner: &str, root: &str) -> &'static str {
    let plat = Plat::host();
    let mut dir = owner.to_owned();
    for _ in 0..12 {
        let names: HashSet<String> = names_of(&dir).into_iter().map(|n| n.to_lowercase()).collect();
        if names.contains("pnpm-lock.yaml") {
            return "pnpm";
        }
        if names.contains("yarn.lock") {
            return "yarn";
        }
        if names.contains("bun.lockb") || names.contains("bun.lock") {
            return "bun";
        }
        if names.contains("package-lock.json") || names.contains("npm-shrinkwrap.json") {
            return "npm";
        }
        if guard::path_key(&dir, plat) == guard::path_key(root, plat) {
            break;
        }
        let up = guard::parent(&dir, plat);
        if up == dir {
            break;
        }
        dir = up;
    }
    "npm"
}

pub fn restore_of(hit: &JunkHit) -> String {
    match hit.kind {
        "node" => match node_manager(&hit.owner, &hit.root) {
            "yarn" => "yarn".into(),
            m => format!("{m} install"),
        },
        "pnpm" => "pnpm install".into(),
        "web" => match node_manager(&hit.owner, &hit.root) {
            "npm" => "npm run build".into(),
            m => format!("{m} run build"),
        },
        "gradle" => "./gradlew build".into(),
        "flutter" => "flutter pub get".into(),
        "rust" => "cargo build".into(),
        "maven" => "mvn package".into(),
        _ => {
            let names: HashSet<String> = names_of(&hit.owner).into_iter().map(|n| n.to_lowercase()).collect();
            if names.contains("requirements.txt") {
                "python -m venv .venv && pip install -r requirements.txt".into()
            } else if names.contains("pyproject.toml") || names.contains("setup.py") {
                "python -m venv .venv && pip install -e .".into()
            } else {
                "python -m venv .venv".into()
            }
        }
    }
}
