use super::*;

pub fn busy_win(file: &str) -> bool {
    match std::fs::OpenOptions::new().read(true).write(true).open(file) {
        Ok(_) => false,
        Err(e) => matches!(e.raw_os_error(), Some(32 | 33 | 5)) || e.kind() == std::io::ErrorKind::PermissionDenied,
    }
}

pub(super) enum BinKind {
    Win,
    Mac(String),
    Dir(String),
}

pub struct RealSysIo {
    plat: Plat,
    procs_file: Option<String>,
    bin: BinKind,
}

pub(super) fn dir_bin_size(dir: &str) -> Option<(u64, u64)> {
    let names: Vec<String> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    let (bytes, _, _) = tree_info(dir, &AtomicBool::new(false), f64::INFINITY)?;
    Some((bytes, names.len() as u64))
}

#[cfg(windows)]
pub(super) fn win_bin_size() -> Option<(u64, u64)> {
    use windows::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
    let mut q = SHQUERYRBINFO { cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32, i64Size: 0, i64NumItems: 0 };
    unsafe { SHQueryRecycleBinW(windows::core::PCWSTR::null(), &mut q) }.ok()?;
    Some((q.i64Size.max(0) as u64, q.i64NumItems.max(0) as u64))
}

#[cfg(not(windows))]
pub(super) fn win_bin_size() -> Option<(u64, u64)> {
    None
}

#[cfg(windows)]
pub(super) fn win_bin_empty() -> Result<(), String> {
    use windows::Win32::UI::Shell::SHEmptyRecycleBinW;
    match unsafe { SHEmptyRecycleBinW(None, windows::core::PCWSTR::null(), 7) } {
        Ok(()) => Ok(()),
        Err(e) if e.code().0 == -2147418113 => Ok(()),
        Err(_) => Err("EBIN".into()),
    }
}

#[cfg(not(windows))]
pub(super) fn win_bin_empty() -> Result<(), String> {
    Err("EBIN".into())
}

impl SysIo for RealSysIo {
    fn procs(&self) -> Vec<String> {
        if let Some(f) = &self.procs_file {
            return std::fs::read_to_string(f).unwrap_or_default().lines().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect();
        }
        core_procs::table().map(|rows| rows.into_iter().map(|r| proc_name(&r.name)).collect()).unwrap_or_default()
    }

    fn apps(&self) -> Vec<String> {
        if self.procs_file.is_some() || self.plat != Plat::Mac {
            return Vec::new();
        }
        let out = run("lsappinfo", &["list".to_owned()], Duration::from_secs(30)).stdout;
        parse_lsappinfo(&out)
    }

    fn bin_size(&self) -> Option<(u64, u64)> {
        match &self.bin {
            BinKind::Win => win_bin_size(),
            BinKind::Mac(trash) => {
                let names: Vec<String> = std::fs::read_dir(trash).ok()?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
                let (bytes, _, _) = tree_info(trash, &AtomicBool::new(false), f64::INFINITY)?;
                Some((bytes, names.iter().filter(|n| *n != ".DS_Store").count() as u64))
            }
            BinKind::Dir(d) => dir_bin_size(d),
        }
    }

    fn bin_empty(&self) -> Result<(), String> {
        match &self.bin {
            BinKind::Win => win_bin_empty(),
            BinKind::Mac(_) => {
                let r = run("osascript", &["-e".to_owned(), "tell application \"Finder\" to empty trash".to_owned()], Duration::from_secs(300));
                if r.ok {
                    Ok(())
                } else {
                    Err("EBIN".into())
                }
            }
            BinKind::Dir(d) => {
                for e in std::fs::read_dir(d).map_err(|_| "EBIN".to_owned())?.flatten() {
                    let p = e.path();
                    let r = match e.file_type() {
                        Ok(ft) if ft.is_dir() && !ft.is_symlink() => std::fs::remove_dir_all(&p),
                        _ => std::fs::remove_file(&p).or_else(|_| std::fs::remove_dir(&p)),
                    };
                    r.map_err(|_| "EBIN".to_owned())?;
                }
                Ok(())
            }
        }
    }

    fn busy(&self, file: &str) -> bool {
        self.plat == Plat::Win && busy_win(file)
    }
}

pub fn parse_lsappinfo(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("bundleID=\"") {
        let after = &rest[i + 10..];
        let Some(end) = after.find('"') else { break };
        out.push(after[..end].to_owned());
        rest = &after[end..];
    }
    for line in text.lines() {
        let t = line.trim_start();
        let digits = t.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 {
            continue;
        }
        let Some(r) = t[digits..].strip_prefix(')') else { continue };
        let r = r.trim_start();
        let Some(r) = r.strip_prefix('"') else { continue };
        if let Some(end) = r.find('"') {
            out.push(r[..end].to_owned());
        }
    }
    out
}

pub fn system_deps(plat: Plat, home: &str, env: &dyn Fn(&str) -> Option<String>, downloads: Option<String>, fake: Option<String>) -> SysDeps {
    let tmp = std::env::temp_dir().to_string_lossy().into_owned();
    let roots = sys_roots(plat, home, env, downloads, &tmp, fake.as_deref());
    let procs_file = fake.as_ref().map(|f| guard::join(f, "procs.txt", plat));
    let bin = match (&roots.bin, plat) {
        (Some(b), _) => BinKind::Dir(b.clone()),
        (None, Plat::Win) => BinKind::Win,
        (None, _) => BinKind::Mac(guard::join(home, ".Trash", plat)),
    };
    SysDeps { roots, io: Box::new(RealSysIo { plat, procs_file, bin }) }
}
