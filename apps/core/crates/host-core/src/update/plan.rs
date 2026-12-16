use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::error::UpdateError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Attach { file: PathBuf, mount: PathBuf },
    WaitExit(u32),
    RemoveAll(PathBuf),
    ReplaceBundle { src: PathBuf, staged: PathBuf, dest: PathBuf },
    StripQuarantine(PathBuf),
    Detach(PathBuf),
    Open(PathBuf),
    RunInstaller { file: PathBuf, args: Vec<String> },
}

impl Step {
    fn runs_after_failure(&self) -> bool {
        matches!(self, Step::RemoveAll(_) | Step::Detach(_) | Step::Open(_))
    }

    fn best_effort(&self) -> bool {
        matches!(self, Step::WaitExit(_) | Step::RemoveAll(_) | Step::StripQuarantine(_) | Step::Detach(_) | Step::Open(_))
    }
}

pub trait Runner {
    fn exec(&mut self, step: &Step) -> bool;
    fn find_app(&mut self, mount: &Path) -> Option<String>;
}

pub fn run_plan(steps: &[Step], runner: &mut dyn Runner) -> Result<(), UpdateError> {
    let mut failed = false;
    for step in steps {
        if failed && !step.runs_after_failure() {
            continue;
        }
        if !runner.exec(step) && !step.best_effort() {
            failed = true;
        }
    }
    if failed {
        Err(UpdateError::Io)
    } else {
        Ok(())
    }
}

pub fn mac_apply_plan(pid: u32, mount: &Path, src_app: &Path, dest_app: &Path) -> Vec<Step> {
    let staged = PathBuf::from(format!("{}.ccm-new", dest_app.display()));
    vec![
        Step::WaitExit(pid),
        Step::RemoveAll(staged.clone()),
        Step::ReplaceBundle { src: src_app.to_path_buf(), staged: staged.clone(), dest: dest_app.to_path_buf() },
        Step::RemoveAll(staged),
        Step::StripQuarantine(dest_app.to_path_buf()),
        Step::Detach(mount.to_path_buf()),
        Step::Open(dest_app.to_path_buf()),
    ]
}

pub fn mac_bundle_name_ok(app_name: &str, expected: &str) -> bool {
    app_name == expected
}

pub fn mac_prepare(runner: &mut dyn Runner, file: &Path, mount: &Path, pid: u32, dest_app: &Path, expected_bundle: Option<&str>) -> Result<Vec<Step>, UpdateError> {
    if !runner.exec(&Step::Attach { file: file.to_path_buf(), mount: mount.to_path_buf() }) {
        return Err(UpdateError::Io);
    }
    let found = runner.find_app(mount);
    let app = match (found, expected_bundle) {
        (Some(a), Some(want)) if mac_bundle_name_ok(&a, want) => a,
        (Some(a), None) => a,
        (Some(_), Some(_)) => {
            runner.exec(&Step::Detach(mount.to_path_buf()));
            return Err(UpdateError::WrongChannel);
        }
        (None, _) => {
            runner.exec(&Step::Detach(mount.to_path_buf()));
            return Err(UpdateError::Io);
        }
    };
    Ok(mac_apply_plan(pid, mount, &mount.join(app), dest_app))
}

pub fn win_plan(file: &Path, args: &[&str]) -> Vec<Step> {
    vec![Step::RunInstaller { file: file.to_path_buf(), args: args.iter().map(|a| (*a).to_owned()).collect() }]
}

pub fn old_of(dest: &Path) -> PathBuf {
    PathBuf::from(format!("{}.ccm-old", dest.display()))
}

fn q(p: &Path) -> String {
    super::sh_quote(&p.to_string_lossy())
}

pub fn render_sh(steps: &[Step]) -> String {
    let mut out = vec!["#!/bin/sh".to_owned()];
    for step in steps {
        match step {
            Step::WaitExit(pid) => out.push(format!("while kill -0 {pid} 2>/dev/null; do sleep 0.5; done")),
            Step::RemoveAll(p) => out.push(format!("rm -rf {}", q(p))),
            Step::ReplaceBundle { src, staged, dest } => {
                let old = old_of(dest);
                out.push(format!("if ditto {} {}; then", q(src), q(staged)));
                out.push(format!("  rm -rf {}", q(&old)));
                out.push(format!("  if mv {} {}; then", q(dest), q(&old)));
                out.push(format!("    if mv {} {}; then rm -rf {}; else mv {} {}; fi", q(staged), q(dest), q(&old), q(&old), q(dest)));
                out.push("  fi".to_owned());
                out.push("fi".to_owned());
            }
            Step::StripQuarantine(p) => out.push(format!("xattr -dr com.apple.quarantine {} 2>/dev/null", q(p))),
            Step::Detach(m) => out.push(format!("hdiutil detach {} -quiet || hdiutil detach {} -force -quiet", q(m), q(m))),
            Step::Open(p) => out.push(format!("open {}", q(p))),
            Step::Attach { file, mount } => out.push(format!("hdiutil attach -nobrowse -readonly -noautoopen -mountpoint {} {}", q(mount), q(file))),
            Step::RunInstaller { file, args } => {
                let rest: Vec<String> = args.iter().map(|a| super::sh_quote(a)).collect();
                out.push(format!("{} {}", q(file), rest.join(" ")).trim_end().to_owned());
            }
        }
    }
    out.push("rm -f \"$0\"".to_owned());
    out.push(String::new());
    out.join("\n")
}

fn run(cmd: &str, args: &[&std::ffi::OsStr]) -> bool {
    Command::new(cmd).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

pub struct SysRunner;

impl Runner for SysRunner {
    fn exec(&mut self, step: &Step) -> bool {
        use std::ffi::OsStr;
        let o = |s: &'static str| OsStr::new(s);
        match step {
            Step::Attach { file, mount } => run("hdiutil", &[o("attach"), o("-nobrowse"), o("-readonly"), o("-noautoopen"), o("-mountpoint"), mount.as_os_str(), file.as_os_str()]),
            Step::Detach(m) => run("hdiutil", &[o("detach"), m.as_os_str(), o("-quiet")]) || run("hdiutil", &[o("detach"), m.as_os_str(), o("-force"), o("-quiet")]),
            Step::RemoveAll(p) => {
                let _ = std::fs::remove_dir_all(p);
                true
            }
            Step::ReplaceBundle { src, staged, dest } => {
                let _ = std::fs::remove_dir_all(staged);
                let old = old_of(dest);
                if !run("ditto", &[src.as_os_str(), staged.as_os_str()]) {
                    return false;
                }
                let _ = std::fs::remove_dir_all(&old);
                if std::fs::rename(dest, &old).is_err() {
                    return false;
                }
                if std::fs::rename(staged, dest).is_err() {
                    let _ = std::fs::rename(&old, dest);
                    return false;
                }
                let _ = std::fs::remove_dir_all(&old);
                true
            }
            Step::StripQuarantine(p) => run("xattr", &[o("-dr"), o("com.apple.quarantine"), p.as_os_str()]),
            Step::Open(p) => run("open", &[p.as_os_str()]),
            Step::WaitExit(_) => true,
            Step::RunInstaller { file, args } => {
                let a: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
                Command::new(file).args(a).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_ok()
            }
        }
    }

    fn find_app(&mut self, mount: &Path) -> Option<String> {
        std::fs::read_dir(mount).ok()?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| n.ends_with(".app"))
    }
}
