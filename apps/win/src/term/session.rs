use super::cmd_gate::PromptScan;
use super::marks::SharedMarks;
use crate::vm::launch::launch_argv;
use alacritty_terminal::term::Config;
use alacritty_terminal::vte::ansi::{CursorShape, CursorStyle};
use parking_lot::{Mutex, MutexGuard};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};
use term_core::{DEFAULT_SCROLLBACK, ModelConfig, ModelEvent, SLACK_LINES, TermModel};
use thiserror::Error;

const READ_CHUNK: usize = 16 * 1024;

pub fn default_cursor(model: &mut TermModel, scrollback: usize) {
    let config = Config { scrolling_history: scrollback + SLACK_LINES, default_cursor_style: CursorStyle { shape: CursorShape::Block, blinking: true }, ..Config::default() };
    model.term_mut().set_options(config);
    let _ = model.take_events();
}

fn new_model(cols: u16, rows: u16) -> TermModel {
    let mut model = TermModel::new(ModelConfig::new(cols, rows));
    default_cursor(&mut model, DEFAULT_SCROLLBACK);
    model
}

#[derive(Debug, Error)]
pub enum TermError {
    #[error("pty: {0}")]
    Pty(String),
}

struct Pty {
    writer: Mutex<Box<dyn Write + Send>>,
    master: Mutex<Box<dyn MasterPty + Send>>,
    child: Mutex<Box<dyn Child + Send + Sync>>,
}

pub trait RemotePty: Send + Sync {
    fn input(&self, data: &[u8]) -> bool;
    fn resize(&self, cols: u16, rows: u16);
    fn close(&self);
}

pub struct LocalPty(pub bool);

impl gpui::Global for LocalPty {}

pub type SharedPrompt = Arc<Mutex<PromptScan>>;

fn feed_model(model: &Mutex<TermModel>, prompt: &Mutex<PromptScan>, bytes: &[u8]) {
    let mut m = model.lock();
    let at = m.feed(bytes);
    if !at.is_empty() {
        prompt.lock().feed(&m, &at);
    }
}

#[derive(Clone)]
pub struct TermFeed {
    model: Arc<Mutex<TermModel>>,
    exited: Arc<AtomicBool>,
    marks: SharedMarks,
    prompt: SharedPrompt,
    wake: async_channel::Sender<()>,
}

impl TermFeed {
    pub fn new(cols: u16, rows: u16, wake: async_channel::Sender<()>) -> TermFeed {
        TermFeed { model: Arc::new(Mutex::new(new_model(cols, rows))), exited: Arc::new(AtomicBool::new(false)), marks: SharedMarks::default(), prompt: SharedPrompt::default(), wake }
    }

    pub fn data(&self, bytes: &[u8]) {
        feed_model(&self.model, &self.prompt, bytes);
        let _ = self.wake.try_send(());
    }

    pub fn replay(&self, bytes: &[u8]) {
        {
            let mut m = self.model.lock();
            let at = m.feed(bytes);
            if !at.is_empty() {
                self.prompt.lock().feed(&m, &at);
            }
            let _ = m.take_events();
        }
        let _ = self.wake.try_send(());
    }

    pub fn marks(&self) -> SharedMarks {
        self.marks.clone()
    }

    pub fn wake(&self) {
        let _ = self.wake.try_send(());
    }

    pub fn end(&self) {
        self.exited.store(true, Ordering::Release);
        let _ = self.wake.try_send(());
    }
}

pub struct TermSession {
    model: Arc<Mutex<TermModel>>,
    pty: Option<Pty>,
    remote: Option<Box<dyn RemotePty>>,
    exited: Arc<AtomicBool>,
    marks: SharedMarks,
    prompt: SharedPrompt,
    submitted: Mutex<(u64, i64)>,
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize { rows: rows.max(1), cols: cols.max(1), pixel_width: 0, pixel_height: 0 }
}

impl TermSession {
    pub fn screen(ansi: &str, cols: u16, rows: u16) -> TermSession {
        TermSession::bytes(ansi.as_bytes(), cols, rows)
    }

    pub fn bytes(data: &[u8], cols: u16, rows: u16) -> TermSession {
        let session = TermSession::from_model(new_model(cols, rows));
        feed_model(&session.model, &session.prompt, data);
        session
    }

    pub fn from_model(model: TermModel) -> TermSession {
        TermSession { model: Arc::new(Mutex::new(model)), pty: None, remote: None, exited: Arc::new(AtomicBool::new(false)), marks: SharedMarks::default(), prompt: SharedPrompt::default(), submitted: Mutex::default() }
    }

    pub fn shares_model(&self) -> bool {
        self.remote.is_some()
    }

    pub fn remote(feed: &TermFeed, remote: Box<dyn RemotePty>) -> TermSession {
        TermSession { model: feed.model.clone(), pty: None, remote: Some(remote), exited: feed.exited.clone(), marks: feed.marks.clone(), prompt: feed.prompt.clone(), submitted: Mutex::default() }
    }

    pub fn shell(cols: u16, rows: u16, cwd: Option<PathBuf>, wake: async_channel::Sender<()>) -> Result<TermSession, TermError> {
        TermSession::spawn(cols, rows, cwd, None, wake)
    }

    pub fn spawn(cols: u16, rows: u16, cwd: Option<PathBuf>, program: Option<&str>, wake: async_channel::Sender<()>) -> Result<TermSession, TermError> {
        let err = |e: &dyn std::fmt::Display| TermError::Pty(e.to_string());
        let pair = native_pty_system().openpty(size(cols, rows)).map_err(|e| err(&e))?;
        let mut cmd = match program {
            Some(p) => CommandBuilder::from_argv(launch_argv(p, cfg!(windows), std::env::var("SHELL").ok().as_deref()).into_iter().map(Into::into).collect()),
            None => CommandBuilder::new_default_prog(),
        };
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        if let Some(dir) = cwd.filter(|d| d.is_dir()).or_else(dirs::home_dir) {
            cmd.cwd(dir);
        }
        let child = pair.slave.spawn_command(cmd).map_err(|e| err(&e))?;
        drop(pair.slave);
        let reader = pair.master.try_clone_reader().map_err(|e| err(&e))?;
        let writer = pair.master.take_writer().map_err(|e| err(&e))?;
        let model = Arc::new(Mutex::new(new_model(cols, rows)));
        let exited = Arc::new(AtomicBool::new(false));
        let (marks, prompt) = (SharedMarks::default(), SharedPrompt::default());
        marks.lock().pid = child.process_id();
        let pty = Pty { writer: Mutex::new(writer), master: Mutex::new(pair.master), child: Mutex::new(child) };
        let session = TermSession { model: model.clone(), pty: Some(pty), remote: None, exited: exited.clone(), marks, prompt: prompt.clone(), submitted: Mutex::default() };
        std::thread::Builder::new().name("orrery-pty-read".into()).spawn(move || read_loop(reader, model, prompt, exited, wake)).map_err(|e| TermError::Pty(e.to_string()))?;
        Ok(session)
    }

    pub fn marks(&self) -> SharedMarks {
        self.marks.clone()
    }

    pub fn prompt(&self) -> SharedPrompt {
        self.prompt.clone()
    }

    pub fn model(&self) -> MutexGuard<'_, TermModel> {
        self.model.lock()
    }

    pub fn model_handle(&self) -> Weak<Mutex<TermModel>> {
        Arc::downgrade(&self.model)
    }

    pub fn submitted(&self) -> (u64, i64) {
        *self.submitted.lock()
    }

    fn note_submit(&self, bytes: &[u8]) {
        if !bytes.contains(&b'\r') || bytes.starts_with(b"\x1b[200~") {
            return;
        }
        let at = super::problem_cursor::cursor_abs(&self.model.lock());
        let mut s = self.submitted.lock();
        *s = (s.0 + 1, at);
    }

    pub fn is_live(&self) -> bool {
        self.has_pty() && !self.exited.load(Ordering::Acquire)
    }

    pub fn has_pty(&self) -> bool {
        self.pty.is_some() || self.remote.is_some()
    }

    pub fn write(&self, bytes: &[u8]) {
        self.note_submit(bytes);
        if let Some(r) = &self.remote {
            if !r.input(bytes) {
                self.exited.store(true, Ordering::Release);
            }
            return;
        }
        let Some(pty) = &self.pty else { return };
        let mut w = pty.writer.lock();
        if w.write_all(bytes).and_then(|_| w.flush()).is_err() {
            self.exited.store(true, Ordering::Release);
        }
    }

    pub fn answer_queries(&self) -> Vec<String> {
        let events = self.model.lock().take_events();
        let mut copied = Vec::new();
        for ev in events {
            match ev {
                ModelEvent::PtyWrite(bytes) => self.write(&bytes),
                ModelEvent::Clipboard(text) => copied.push(text),
                _ => {}
            }
        }
        copied
    }

    pub fn resize(&self, cols: u16, rows: u16) -> bool {
        {
            let mut m = self.model.lock();
            if m.cols() == cols && m.rows() == rows {
                return false;
            }
            m.resize(cols, rows);
        }
        if let Some(pty) = &self.pty {
            let _ = pty.master.lock().resize(size(cols, rows));
        }
        if let Some(r) = &self.remote {
            r.resize(cols, rows);
        }
        true
    }
}

impl Drop for TermSession {
    fn drop(&mut self) {
        if let Some(pty) = &self.pty {
            let _ = pty.child.lock().kill();
        }
        if let Some(r) = &self.remote {
            r.close();
        }
    }
}

fn read_loop(mut reader: Box<dyn Read + Send>, model: Arc<Mutex<TermModel>>, prompt: SharedPrompt, exited: Arc<AtomicBool>, wake: async_channel::Sender<()>) {
    let mut buf = vec![0u8; READ_CHUNK];
    loop {
        match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                feed_model(&model, &prompt, &buf[..n]);
                if wake.try_send(()).is_err() && wake.is_closed() {
                    return;
                }
            }
        }
    }
    exited.store(true, Ordering::Release);
    let _ = wake.try_send(());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_renders_text() {
        let s = TermSession::screen("hello \x1b[31mred\x1b[0m\r\nnext", 40, 5);
        assert!(s.model().screen_text().contains("hello red"));
        assert!(!s.is_live());
        assert!(s.resize(50, 6));
        assert!(!s.resize(50, 6));
    }

    #[cfg(unix)]
    #[test]
    fn shell_echoes_input() {
        let (tx, rx) = async_channel::bounded(1);
        let s = TermSession::shell(80, 24, None, tx).expect("spawn shell");
        s.write(b"echo orrery-$((40+2))\r");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut seen = false;
        while std::time::Instant::now() < deadline && !seen {
            let _ = rx.recv_blocking();
            seen = s.model().screen_text().contains("orrery-42");
        }
        assert!(seen);
    }
}
