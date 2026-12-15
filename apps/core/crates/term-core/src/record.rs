use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::client::ClientEvent;

pub const FORMAT: u32 = 1;
pub const DEFAULT_SCROLLBACK: usize = 3000;

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Feed { to: usize, at_ms: u64 },
    Resize { cols: u16, rows: u16, at_ms: u64 },
}

#[derive(Debug, Clone, Default)]
pub struct Recording {
    pub cols: u16,
    pub rows: u16,
    pub scrollback: usize,
    pub preset: Option<String>,
    pub si: Option<String>,
    pub source: String,
    pub bytes: Vec<u8>,
    pub steps: Vec<Step>,
    pub exit_code: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Exit,
    Idle(Duration),
    Total(Duration),
}

impl Recording {
    pub fn new(cols: u16, rows: u16, source: &str) -> Recording {
        Recording { cols, rows, scrollback: DEFAULT_SCROLLBACK, source: source.into(), ..Recording::default() }
    }

    pub fn push_data(&mut self, data: &[u8], at_ms: u64) {
        if data.is_empty() {
            return;
        }
        self.bytes.extend_from_slice(data);
        let to = self.bytes.len();
        match self.steps.last_mut() {
            Some(Step::Feed { to: last, at_ms: t }) => {
                *last = to;
                *t = at_ms;
            }
            _ => self.steps.push(Step::Feed { to, at_ms }),
        }
    }

    pub fn push_resize(&mut self, cols: u16, rows: u16, at_ms: u64) {
        if self.steps.is_empty() && self.bytes.is_empty() {
            self.cols = cols;
            self.rows = rows;
            return;
        }
        self.steps.push(Step::Resize { cols, rows, at_ms });
    }

    pub fn meta(&self) -> Value {
        let steps: Vec<Value> = self
            .steps
            .iter()
            .map(|s| match s {
                Step::Feed { to, at_ms } => json!({ "op": "feed", "to": to, "at_ms": at_ms }),
                Step::Resize { cols, rows, at_ms } => {
                    json!({ "op": "resize", "cols": cols, "rows": rows, "at_ms": at_ms })
                }
            })
            .collect();
        json!({
            "format": FORMAT,
            "source": self.source,
            "cols": self.cols,
            "rows": self.rows,
            "scrollback": self.scrollback,
            "preset": self.preset,
            "si": self.si,
            "exit_code": self.exit_code,
            "steps": steps,
        })
    }

    pub fn write(&self, dir: &Path, name: &str) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        std::fs::write(dir.join(format!("{name}.bin")), &self.bytes)?;
        let text = serde_json::to_string_pretty(&self.meta()).map_err(std::io::Error::other)?;
        std::fs::write(dir.join(format!("{name}.json")), text + "\n")
    }
}

pub fn validate(meta: &Value, bin_len: usize) -> Result<(), String> {
    let num = |k: &str| meta[k].as_u64().ok_or_else(|| format!("thiếu số `{k}`"));
    if num("cols")? == 0 || num("rows")? == 0 {
        return Err("cols / rows bằng 0".into());
    }
    num("scrollback")?;
    let steps = meta["steps"].as_array().ok_or("thiếu `steps`")?;
    let mut last = 0usize;
    let mut last_ms = 0u64;
    for (i, s) in steps.iter().enumerate() {
        match s["op"].as_str() {
            Some("feed") => {
                let to = s["to"].as_u64().ok_or_else(|| format!("step {i}: thiếu `to`"))? as usize;
                if to < last || to > bin_len {
                    return Err(format!("step {i}: offset {to} ngoài [{last}, {bin_len}]"));
                }
                last = to;
            }
            Some("resize") => {
                let ok = s["cols"].as_u64().is_some_and(|c| c > 0) && s["rows"].as_u64().is_some_and(|r| r > 0);
                if !ok {
                    return Err(format!("step {i}: resize thiếu cols / rows"));
                }
            }
            other => return Err(format!("step {i}: op lạ {other:?}")),
        }
        if let Some(ms) = s["at_ms"].as_u64() {
            if ms < last_ms {
                return Err(format!("step {i}: at_ms lùi"));
            }
            last_ms = ms;
        }
    }
    if last != bin_len {
        return Err(format!("bin dài {bin_len} nhưng step cuối chỉ tới {last}"));
    }
    Ok(())
}

pub async fn capture(rx: &mut UnboundedReceiver<ClientEvent>, rec: &mut Recording, stop: Stop) {
    let start = Instant::now();
    let total = match stop {
        Stop::Total(d) => Some(d),
        _ => None,
    };
    let idle = match stop {
        Stop::Idle(d) => Some(d),
        _ => None,
    };
    loop {
        let wait = match (total, idle) {
            (Some(t), _) => t.saturating_sub(start.elapsed()),
            (_, Some(i)) => i,
            _ => Duration::from_secs(3600),
        };
        let ev = match tokio::time::timeout(wait, rx.recv()).await {
            Ok(Some(ev)) => ev,
            _ => return,
        };
        let at_ms = start.elapsed().as_millis() as u64;
        match ev {
            ClientEvent::Ready { preset, si, .. } => {
                if rec.preset.is_none() {
                    rec.preset = Some(preset);
                }
                if rec.si.is_none() {
                    rec.si = si;
                }
            }
            ClientEvent::Data(chunk) => rec.push_data(chunk.as_slice(), at_ms),
            ClientEvent::Resized { cols, rows } => rec.push_resize(cols, rows, at_ms),
            ClientEvent::Exit { code } => {
                rec.exit_code = Some(code);
                if stop == Stop::Exit {
                    return;
                }
            }
            ClientEvent::Gone | ClientEvent::Disconnected { .. } => return,
            _ => {}
        }
        if let Some(t) = total {
            if start.elapsed() >= t {
                return;
            }
        }
    }
}
