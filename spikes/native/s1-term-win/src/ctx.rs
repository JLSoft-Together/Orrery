use crate::core::{Core, SpawnSpec};
use crate::link;
use crate::metrics::{Csv, Metrics};
use crate::pane::Pane;
use crate::win::{find_hwnd, Hwnd};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tokio::sync::Notify;

pub struct Ctx {
    pub rt: Handle,
    pub core: Arc<Core>,
    pub metrics: Arc<Metrics>,
    pub csv: Arc<Csv>,
    pub wake: Arc<Notify>,
    pub panes: Vec<Arc<Pane>>,
    pub window: bool,
    pub refresh_hz: f64,
    pub exe: PathBuf,
    pub bench: PathBuf,
}

pub fn spec_for(kind: &str, ctx: &Ctx) -> SpawnSpec {
    let exe = ctx.exe.to_string_lossy().into_owned();
    let cwd = ctx.bench.to_string_lossy().into_owned();
    let mut parts = kind.split(':');
    let head = parts.next().unwrap_or("ps");
    let a: Vec<&str> = parts.collect();
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let cfg = |name: &str, var: &str| vec![(var.to_owned(), ctx.bench.join("data").join(name).to_string_lossy().into_owned())];
    let mut spec = SpawnSpec { cwd, ..SpawnSpec::default() };
    match head {
        "bash" => {
            spec.file = "C:/Program Files/Git/bin/bash.exe".into();
            spec.args = s(&["--noprofile", "--norc", "-i"]);
        }
        "cmd" => {
            spec.file = "cmd.exe".into();
            spec.args = s(&["/q"]);
        }
        "rate" => {
            spec.file = exe;
            spec.args = s(&["--emit-rate", a.first().copied().unwrap_or("1000000"), "--secs", a.get(1).copied().unwrap_or("20")]);
        }
        "tui" => {
            spec.file = exe;
            spec.args = s(&["--emit-tui", "--secs", a.first().copied().unwrap_or("20")]);
        }
        "mouse" => {
            spec.file = exe;
            spec.args = s(&["--emit-mouse", "--secs", a.first().copied().unwrap_or("60")]);
        }
        "vim" => {
            spec.file = "C:/Program Files/Git/usr/bin/vim.exe".into();
            let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/view.rs").to_string_lossy().into_owned();
            spec.args = vec!["-u".into(), "NONE".into(), "-N".into(), "-c".into(), "syntax on".into(), "-c".into(), "set background=dark".into(), "-c".into(), "split".into(), src];
        }
        "claude" => {
            spec.file = "cmd.exe".into();
            spec.args = s(&["/d", "/c", "claude"]);
            spec.env = cfg("claude-cfg", "CLAUDE_CONFIG_DIR");
        }
        "codex" => {
            spec.file = "cmd.exe".into();
            spec.args = s(&["/d", "/c", "codex"]);
            spec.env = cfg("codex-home", "CODEX_HOME");
        }
        _ => {
            spec.file = "powershell.exe".into();
            spec.args = s(&["-NoLogo", "-NoProfile"]);
        }
    }
    spec
}

impl Ctx {
    pub fn new_pane(&self, index: usize, kind: &str, cols: u16, rows: u16) -> Arc<Pane> {
        let pane = Pane::new(index, cols, rows, self.wake.clone());
        link::open(&self.rt, &self.core, pane.clone(), spec_for(kind, self), cols, rows);
        pane
    }

    pub fn wait(&self, timeout: Duration, mut cond: impl FnMut() -> bool) -> bool {
        let end = Instant::now() + timeout;
        while Instant::now() < end {
            if cond() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        cond()
    }

    pub fn hwnd(&self) -> Option<Hwnd> {
        let pid = std::process::id();
        let mut found = None;
        self.wait(Duration::from_secs(15), || {
            found = find_hwnd(pid).map(Hwnd);
            found.is_some()
        });
        if let Some(h) = found {
            h.focus();
            std::thread::sleep(Duration::from_millis(500));
        }
        found
    }

    pub fn wait_prompt(&self, pane: &Pane, kind: &str) -> bool {
        let needle = if kind.starts_with("bash") { "$" } else if kind.starts_with("cmd") { ">" } else { "PS " };
        self.wait(Duration::from_secs(20), || pane.screen_text().contains(needle))
    }

    pub fn sentinel_cmd(kind: &str) -> (&'static str, &'static str) {
        if kind.starts_with("bash") { ("S1_BASH_DONE", "echo S1_BASH\"\"_DONE") } else if kind.starts_with("cmd") { ("S1_CMD_DONE", "echo S1_CMD^_DONE") } else { ("S1_PS_DONE", "Write-Output ('S1_PS'+'_DONE')") }
    }
}
