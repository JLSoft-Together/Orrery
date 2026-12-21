use super::git::GitError;
use super::git_flow::CANCELLED;
use parking_lot::Mutex;
use std::io::{Read, Write};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

pub const MAX_OUTPUT: usize = 8 << 20;
pub const PIPE_GRACE: Duration = Duration::from_secs(3);
const MAX_ERR: usize = 1 << 14;
const POLL: Duration = Duration::from_millis(15);
const CONFIG: [&str; 10] = ["-c", "status.renames=true", "-c", "core.quotePath=false", "-c", "diff.suppressBlankEmpty=false", "-c", "color.ui=false", "-c", "apply.ignoreWhitespace=no"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Env {
    Plain,
    Hooks,
}

pub struct GitOutput {
    pub code: i32,
    pub out: String,
    pub err: String,
}

pub struct Run<'a> {
    pub repo: &'a str,
    pub args: &'a [&'a str],
    pub input: Option<String>,
    pub timeout: Duration,
    pub cancel: Option<&'a AtomicBool>,
    pub env: Env,
}

#[derive(Clone, Default)]
struct Sink(Arc<Mutex<Vec<u8>>>);

impl Sink {
    fn text(&self) -> String {
        String::from_utf8_lossy(&std::mem::take(&mut *self.0.lock())).into_owned()
    }

    fn fill(&self, mut r: impl Read, cap: usize) {
        let mut buf = [0u8; 32 * 1024];
        while let Ok(n) = r.read(&mut buf) {
            if n == 0 {
                return;
            }
            let mut to = self.0.lock();
            let room = cap.saturating_sub(to.len()).min(n);
            to.extend_from_slice(&buf[..room]);
        }
    }
}

fn command(run: &Run) -> Command {
    let mut c = Command::new("git");
    if run.env == Env::Plain {
        c.args(CONFIG);
        c.env("GIT_OPTIONAL_LOCKS", "0").env("GIT_LITERAL_PATHSPECS", "1").env("GIT_EDITOR", "true").env("LC_ALL", "C");
    }
    c.arg("-C").arg(run.repo).args(run.args).env("GIT_TERMINAL_PROMPT", "0");
    c.stdin(if run.input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    c
}

#[cfg(windows)]
fn kill_tree(child: &mut Child) {
    use std::os::windows::process::CommandExt;
    let _ = Command::new("taskkill")
        .args(["/PID", &child.id().to_string(), "/T", "/F"])
        .creation_flags(0x0800_0000)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(not(windows))]
fn kill_tree(child: &mut Child) {
    let _ = Command::new("kill")
        .args(["-KILL", "--", &format!("-{}", child.id())])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
    let _ = child.wait();
}

fn wait(child: &mut Child, timeout: Duration, cancel: Option<&AtomicBool>) -> Result<i32, GitError> {
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(s)) => return Ok(s.code().unwrap_or(-1)),
            Ok(None) if cancel.is_some_and(|c| c.load(Ordering::SeqCst)) => {
                kill_tree(child);
                return Err(GitError::Blocked(CANCELLED));
            }
            Ok(None) if Instant::now() >= deadline => {
                kill_tree(child);
                return Err(GitError::TimedOut);
            }
            Ok(None) => std::thread::sleep(POLL),
            Err(_) => return Err(GitError::Unavailable),
        }
    }
}

fn spawn_reader<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx
}

fn start(run: &Run) -> Result<(Child, ChildStdout, Sink, Receiver<()>), GitError> {
    if run.cancel.is_some_and(|c| c.load(Ordering::SeqCst)) {
        return Err(GitError::Blocked(CANCELLED));
    }
    let mut child = command(run).spawn().map_err(|_| GitError::Unavailable)?;
    if let (Some(text), Some(mut stdin)) = (run.input.clone(), child.stdin.take()) {
        std::thread::spawn(move || {
            let _ = stdin.write_all(text.as_bytes());
        });
    }
    let out = child.stdout.take().ok_or(GitError::Unavailable)?;
    let pipe = child.stderr.take().ok_or(GitError::Unavailable)?;
    let err = Sink::default();
    let to = err.clone();
    let done = spawn_reader(move || to.fill(pipe, MAX_ERR));
    Ok((child, out, err, done))
}

pub fn exec(run: &Run) -> Result<GitOutput, GitError> {
    let (mut child, pipe, err, err_done) = start(run)?;
    let out = Sink::default();
    let to = out.clone();
    let out_done = spawn_reader(move || to.fill(pipe, MAX_OUTPUT));
    let code = wait(&mut child, run.timeout, run.cancel)?;
    let whole = out_done.recv_timeout(PIPE_GRACE).is_ok();
    if !whole && run.env == Env::Plain {
        kill_tree(&mut child);
        return Err(GitError::TimedOut);
    }
    if whole {
        let _ = err_done.recv_timeout(PIPE_GRACE);
    }
    Ok(GitOutput { code, out: out.text(), err: err.text() })
}

pub fn exec_stream<T: Send + 'static>(run: &Run, read: impl FnOnce(ChildStdout) -> T + Send + 'static) -> Result<T, GitError> {
    let (mut child, pipe, _, _) = start(run)?;
    let got = spawn_reader(move || read(pipe));
    let code = wait(&mut child, run.timeout, run.cancel)?;
    if code != 0 {
        return Err(GitError::Failed(code));
    }
    let deadline = Instant::now() + run.timeout;
    loop {
        match got.recv_timeout(Duration::from_millis(50)) {
            Ok(v) => return Ok(v),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) if Instant::now() < deadline => {
                if run.cancel.is_some_and(|c| c.load(Ordering::SeqCst)) {
                    return Err(GitError::Blocked(CANCELLED));
                }
            }
            Err(_) => return Err(GitError::TimedOut),
        }
    }
}
