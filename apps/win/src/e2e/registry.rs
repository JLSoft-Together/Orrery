use e2e_proto::{Bounds, NodeInfo};
use gpui::{App, Global, Window, WindowId};
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

const FRAME_KEEP: usize = 4096;
const IDLE_GAP: Duration = Duration::from_millis(250);

#[derive(Clone, Debug, PartialEq)]
pub struct Rec {
    pub id: String,
    pub role: String,
    pub label: String,
    pub value: String,
    pub enabled: bool,
    pub focused: bool,
    pub bounds: Bounds,
    pub order: u64,
    pub frame: u64,
}

#[derive(Default)]
pub struct Registry {
    nodes: HashMap<String, Rec>,
    frame: u64,
    order: u64,
    main: Option<WindowId>,
    window: Bounds,
    last_draw: Option<Instant>,
    draws: VecDeque<(Instant, f64)>,
}

impl Global for Registry {}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameStats {
    pub n: usize,
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub max: f64,
}

pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let ix = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[ix.min(sorted.len() - 1)]
}

pub fn stats_of(mut samples: Vec<f64>) -> FrameStats {
    samples.sort_by(|a, b| a.total_cmp(b));
    FrameStats { n: samples.len(), p50: percentile(&samples, 0.5), p95: percentile(&samples, 0.95), p99: percentile(&samples, 0.99), max: samples.last().copied().unwrap_or(0.0) }
}

impl Registry {
    pub fn begin_frame(&mut self, window: &Window) {
        let id = window.window_handle().window_id();
        if self.main.is_some_and(|m| m != id) {
            return;
        }
        self.main = Some(id);
        self.frame += 1;
        let b = window.bounds();
        self.window = Bounds { x: 0.0, y: 0.0, w: f64::from(f32::from(b.size.width)), h: f64::from(f32::from(b.size.height)) };
        let now = Instant::now();
        if let Some(prev) = self.last_draw.replace(now) {
            let gap = now.duration_since(prev);
            if gap < IDLE_GAP {
                self.draws.push_back((now, gap.as_secs_f64() * 1000.0));
                while self.draws.len() > FRAME_KEEP {
                    self.draws.pop_front();
                }
            }
        }
        self.nodes.retain(|_, r| r.frame + 1 >= self.frame);
    }

    pub fn record(&mut self, window: WindowId, mut rec: Rec) {
        if self.main.is_some_and(|m| m != window) {
            return;
        }
        self.order += 1;
        rec.order = self.order;
        rec.frame = self.frame;
        self.nodes.insert(rec.id.clone(), rec);
    }

    pub fn frame(&self) -> u64 {
        self.frame
    }

    pub fn window_bounds(&self) -> Bounds {
        self.window
    }

    pub fn live(&self) -> Vec<Rec> {
        let mut v: Vec<Rec> = self.nodes.values().filter(|r| r.frame == self.frame).cloned().collect();
        v.sort_by_key(|r| r.order);
        v
    }

    pub fn frames(&self, window_ms: u64) -> FrameStats {
        let from = Instant::now().checked_sub(Duration::from_millis(window_ms));
        stats_of(self.draws.iter().filter(|(t, _)| from.is_none_or(|f| *t >= f)).map(|(_, ms)| *ms).collect())
    }

    pub fn infos(&self) -> Vec<NodeInfo> {
        let win = self.window;
        self.live().into_iter().map(|r| info_of(r, win)).collect()
    }
}

pub fn intersects(a: &Bounds, b: &Bounds) -> bool {
    a.w > 0.0 && a.h > 0.0 && a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

pub fn info_of(r: Rec, window: Bounds) -> NodeInfo {
    let visible = intersects(&r.bounds, &window);
    NodeInfo { id: r.id, role: r.role, label: r.label, value: r.value, bounds: r.bounds, enabled: r.enabled, focused: r.focused, visible, children: Vec::new() }
}

pub fn with<R>(cx: &mut App, f: impl FnOnce(&mut Registry) -> R) -> R {
    f(cx.default_global::<Registry>())
}

pub fn begin_frame(window: &Window, cx: &mut App) {
    with(cx, |r| r.begin_frame(window));
}
