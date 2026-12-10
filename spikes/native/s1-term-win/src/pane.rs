use crate::util::lock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;
use term_core::{ModelConfig, ModelEvent, TermModel};
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::Notify;

pub enum Up {
    Input(Vec<u8>),
    Resize(u16, u16),
}

#[derive(Default)]
struct Wait {
    needle: Vec<u8>,
    tail: Vec<u8>,
    hit: Option<Instant>,
}

#[derive(Clone, Copy, Default)]
pub struct Geo {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub cell_w: f32,
    pub cell_h: f32,
    pub scale: f32,
}

pub struct Pane {
    pub geo: Mutex<Geo>,
    pub index: usize,
    pub model: Mutex<TermModel>,
    pub bytes_in: AtomicU64,
    pub feed_ns: AtomicU64,
    pub feed_seq: AtomicU64,
    pub exited: AtomicBool,
    pub ui_wait: AtomicBool,
    typed: Mutex<Option<(Instant, u8)>>,
    pub ready: AtomicBool,
    pub pid: AtomicU32,
    pub title: Mutex<String>,
    pub up: OnceLock<UnboundedSender<Up>>,
    pub tap: Mutex<Option<Vec<u8>>>,
    pub wake: Arc<Notify>,
    wait: Mutex<Wait>,
}

impl Pane {
    pub fn new(index: usize, cols: u16, rows: u16, wake: Arc<Notify>) -> Arc<Pane> {
        Arc::new(Pane {
            geo: Mutex::new(Geo::default()),
            index,
            model: Mutex::new(TermModel::new(ModelConfig::new(cols, rows))),
            bytes_in: AtomicU64::new(0),
            feed_ns: AtomicU64::new(0),
            feed_seq: AtomicU64::new(0),
            exited: AtomicBool::new(false),
            ui_wait: AtomicBool::new(false),
            typed: Mutex::new(None),
            ready: AtomicBool::new(false),
            pid: AtomicU32::new(0),
            title: Mutex::new(String::new()),
            up: OnceLock::new(),
            tap: Mutex::new(None),
            wake,
            wait: Mutex::new(Wait::default()),
        })
    }

    pub fn send(&self, up: Up) {
        if let Some(tx) = self.up.get() {
            let _ = tx.send(up);
        }
    }

    pub fn input(&self, bytes: &[u8]) {
        if let Some(tap) = lock(&self.tap).as_mut() {
            tap.extend_from_slice(bytes);
        }
        *lock(&self.typed) = Some((Instant::now(), 0));
        self.send(Up::Input(bytes.to_vec()));
    }

    pub fn take_typed(&self) -> bool {
        let mut t = lock(&self.typed);
        match *t {
            Some((at, n)) if at.elapsed().as_millis() < 60 && n < 3 => {
                *t = Some((at, n + 1));
                true
            }
            _ => {
                *t = None;
                false
            }
        }
    }

    pub fn ui_model(&self) -> std::sync::MutexGuard<'_, TermModel> {
        self.ui_wait.store(true, Ordering::Release);
        let m = lock(&self.model);
        self.ui_wait.store(false, Ordering::Release);
        m
    }

    fn yield_to_ui(&self) {
        let t = Instant::now();
        while self.ui_wait.load(Ordering::Acquire) && t.elapsed().as_micros() < 4000 {
            std::thread::yield_now();
        }
    }

    pub fn feed(&self, data: &[u8]) {
        for chunk in data.chunks(16 * 1024) {
            self.yield_to_ui();
            let t = Instant::now();
            let events = {
                let mut m = lock(&self.model);
                m.feed(chunk);
                m.take_events()
            };
            self.feed_ns.fetch_add(t.elapsed().as_nanos() as u64, Ordering::Relaxed);
            self.bytes_in.fetch_add(chunk.len() as u64, Ordering::Relaxed);
            self.feed_seq.fetch_add(1, Ordering::Release);
            self.scan(chunk);
            for ev in events {
                match ev {
                    ModelEvent::PtyWrite(b) => self.send(Up::Input(b)),
                    ModelEvent::Title(t) => *lock(&self.title) = t.unwrap_or_default(),
                    _ => {}
                }
            }
        }
        self.wake.notify_one();
    }

    fn scan(&self, chunk: &[u8]) {
        let mut w = lock(&self.wait);
        if w.needle.is_empty() || w.hit.is_some() {
            return;
        }
        let keep = w.needle.len().saturating_sub(1);
        let mut joined = std::mem::take(&mut w.tail);
        joined.extend_from_slice(chunk);
        if memchr::memmem::find(&joined, &w.needle).is_some() {
            w.hit = Some(Instant::now());
        }
        let from = joined.len().saturating_sub(keep);
        w.tail = joined[from..].to_vec();
    }

    pub fn expect(&self, needle: &str) {
        *lock(&self.wait) = Wait { needle: needle.as_bytes().to_vec(), tail: Vec::new(), hit: None };
    }

    pub fn hit(&self) -> Option<Instant> {
        lock(&self.wait).hit
    }

    pub fn screen_text(&self) -> String {
        self.ui_model().screen_text()
    }

    pub fn resize_model(&self, cols: u16, rows: u16) -> bool {
        let mut m = self.ui_model();
        if m.cols() == cols && m.rows() == rows {
            return false;
        }
        m.resize(cols, rows);
        true
    }
}
