use std::io;
use std::path::{Path, PathBuf};

use core_instance::compat::HIDDEN_ARG;

mod win;
#[cfg(windows)]
pub mod win_io;

pub use win::{approved_bytes, approved_state, installer_may_rewrite, parse_run_value, run_value, state_from_registry, Approval, APPROVED_KEY, RUN_KEY};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Off,
    On,
    OnOther(String),
}

pub fn entry_name() -> &'static str {
    crate::channel::AUTOSTART_NAME
}

pub fn launch_agent_dir(home: &Path) -> PathBuf {
    home.join("Library").join("LaunchAgents")
}

pub fn launch_agent_file(dir: &Path) -> PathBuf {
    dir.join(format!("{}.plist", entry_name()))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

pub fn launch_agent_plist(exe: &str, args: &[&str]) -> String {
    let section: String = std::iter::once(exe).chain(args.iter().copied()).map(|a| format!("<string>{}</string>", escape(a))).collect();
    format!(
        "{}\n{}\n<plist version=\"1.0\">\n  <dict>\n  <key>Label</key>\n  <string>{}</string>\n  <key>AssociatedBundleIdentifiers</key>\n  <array></array>\n  <key>ProgramArguments</key>\n  <array>{}</array>\n  <key>RunAtLoad</key>\n  <true/>\n  </dict>\n</plist>",
        r#"<?xml version="1.0" encoding="UTF-8"?>"#,
        r#"<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">"#,
        escape(entry_name()),
        section
    )
}

pub fn launch_agent_hidden(exe: &str) -> String {
    launch_agent_plist(exe, &[HIDDEN_ARG])
}

pub fn launch_agent_arguments(plist: &str) -> Vec<String> {
    let Some(at) = plist.find("<key>ProgramArguments</key>") else { return Vec::new() };
    let rest = &plist[at..];
    let Some(open) = rest.find("<array>") else { return Vec::new() };
    let Some(close) = rest[open..].find("</array>") else { return Vec::new() };
    let mut body = &rest[open + "<array>".len()..open + close];
    let mut out = Vec::new();
    while let Some(s) = body.find("<string>") {
        let after = &body[s + "<string>".len()..];
        let Some(e) = after.find("</string>") else { break };
        out.push(unescape(&after[..e]));
        body = &after[e + "</string>".len()..];
    }
    out
}

pub fn launch_agent_state(dir: &Path, exe: &str) -> State {
    let Ok(text) = std::fs::read_to_string(launch_agent_file(dir)) else { return State::Off };
    match launch_agent_arguments(&text).into_iter().next() {
        Some(first) if first == exe => State::On,
        Some(first) => State::OnOther(first),
        None => State::Off,
    }
}

pub fn launch_agent_enable(dir: &Path, exe: &str) -> io::Result<()> {
    if exe.is_empty() || !Path::new(exe).is_absolute() || exe.chars().any(char::is_control) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "exe path"));
    }
    std::fs::create_dir_all(dir)?;
    let file = launch_agent_file(dir);
    let mut tmp = file.as_os_str().to_owned();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let tmp = PathBuf::from(tmp);
    let res = std::fs::write(&tmp, launch_agent_hidden(exe)).and_then(|_| std::fs::rename(&tmp, &file));
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

pub fn launch_agent_disable(dir: &Path) -> io::Result<()> {
    match std::fs::remove_file(launch_agent_file(dir)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

pub fn launch_agent_rewrite_if_own(dir: &Path, exe: &str, own_exes: &[&str]) -> io::Result<bool> {
    match launch_agent_state(dir, exe) {
        State::On => Ok(false),
        State::OnOther(p) if own_exes.contains(&p.as_str()) => launch_agent_enable(dir, exe).map(|_| true),
        _ => Ok(false),
    }
}

pub fn mac_exe_in_bundle(bundle: &str, exe_name: &str) -> String {
    format!("{}/Contents/MacOS/{exe_name}", bundle.trim_end_matches('/'))
}

#[cfg(test)]
mod tests;
